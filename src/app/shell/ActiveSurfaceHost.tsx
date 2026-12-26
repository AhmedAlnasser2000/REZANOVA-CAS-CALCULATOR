// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { NewIntegrationRuntime } from '../runtime/useNewIntegrationRuntime';
import type { NewEquationRuntime } from '../runtime/useNewEquationRuntime';
import {
  lazy,
  Suspense,
  type CSSProperties,
  useMemo,
  useState,
  type ReactNode,
} from 'react';
import type { SymbolicDisplayPrefs } from '../../lib/display/symbolic-display';
import {
  workspaceInstanceRuntimeContext,
  type WorkspaceInstance,
} from '../runtime/workspace-instances';
import { resolveWorkspaceSurfaceDescriptor } from '../runtime/workspace-surfaces';
import type {
  HistoryEntry,
  ModeId,
  Settings,
  SettingsPatch,
} from '../../types/calculator';
import {
  GRAPHING_PAGE_WORKSPACE_KIND,
  GUIDE_PAGE_WORKSPACE_KIND,
  HISTORY_PAGE_WORKSPACE_KIND,
  NOTEBOOK_PAGE_WORKSPACE_KIND,
  SETTINGS_PAGE_WORKSPACE_KIND,
} from '../runtime/app-page-workspaces';
import type { GuideWorkspaceProps } from '../workspaces/GuideWorkspace';
import type {
  NotebookSurfaceState,
  NotebookWorkspaceTarget,
} from '../../lib/notebook';
import type { GraphWorkspaceSessionStateV7 } from '../graphing/graph-workspace-session';
import { GraphAxisUnitsContext } from '../graphing/axis-units-context';
import { GraphSpaceContext } from '../graphing/graph-space-context';
import { GraphThreeControlsContext } from '../graphing/three-controls/controls-context';
import type { AxisUnits } from '../../lib/graphing/axes/units';
import type { GraphSpaceV1 } from '../../lib/graphing/contracts/types';
import type { SettingsCategoryId } from './SettingsPage';

const NewIntegrationPage = lazy(() => import('../new-integration/NewIntegrationPage'));
const NewEquationPage = lazy(() => import('../new-equation/NewEquationPage'));
const GraphWorkspacePageHost = lazy(() => import('../graphing/GraphWorkspacePageHost'));
const GuidePage = lazy(() => import('./GuidePage').then((module) => ({
  default: module.GuidePage,
})));
const HistoryPage = lazy(() => import('./HistoryPage').then((module) => ({
  default: module.HistoryPage,
})));
const NotebookPage = lazy(() => import('./NotebookPage').then((module) => ({
  default: module.NotebookPage,
})));
const SettingsPage = lazy(() => import('./SettingsPage').then((module) => ({
  default: module.SettingsPage,
})));

function PageSurfaceSuspense({ children, label }: { children: ReactNode; label: string }) {
  return (
    <Suspense fallback={<div className="app-page-loading" role="status">Loading {label}…</div>}>
      {children}
    </Suspense>
  );
}

type ActiveSurfaceHostProps = {
  newIntegrationRuntime?: NewIntegrationRuntime;
  newEquationRuntime?: NewEquationRuntime;
  activeInstance: WorkspaceInstance | null | undefined;
  guide: GuideWorkspaceProps;
  history: HistoryEntry[];
  modeLabels: Record<ModeId, string>;
  onCopyResult: (latex: string) => void;
  onDeleteHistoryEntry: (id: string) => void;
  onDeleteSelectedHistoryEntries: (ids: string[]) => void;
  onOpenNotebookMathInTool: (target: NotebookWorkspaceTarget, latex: string) => void;
  onPatchSettings: (patch: SettingsPatch) => void;
  onReplayHistoryEntry: (entry: HistoryEntry) => void;
  onResetCalculatorMemory: () => void;
  onResetHistory: () => void;
  closedTabCount?: number;
  onForgetClosedTabs?: () => void;
  onUpdateGraphSurfaceState: (instanceId: string, state: GraphWorkspaceSessionStateV7) => void;
  /** Opens a new Graph tab with the session `build` makes for it (gallery examples). */
  onOpenGraphTab?: (build: (instanceId: string, title: string) => GraphWorkspaceSessionStateV7) => void;
  /** Opens the Settings page in its tab. */
  onOpenSettings: () => void;
  onUpdateNotebookSurfaceState: (instanceId: string, state: NotebookSurfaceState) => void;
  settings: Settings;
  symbolicDisplayPrefs: SymbolicDisplayPrefs;
};

export function ActiveSurfaceHost({
  newIntegrationRuntime,
  newEquationRuntime,
  activeInstance,
  guide,
  history,
  modeLabels,
  onCopyResult,
  onDeleteHistoryEntry,
  onDeleteSelectedHistoryEntries,
  onOpenNotebookMathInTool,
  onPatchSettings,
  onReplayHistoryEntry,
  onResetCalculatorMemory,
  onResetHistory,
  closedTabCount,
  onForgetClosedTabs,
  onUpdateGraphSurfaceState,
  onOpenGraphTab,
  onOpenSettings,
  onUpdateNotebookSurfaceState,
  settings,
  symbolicDisplayPrefs,
}: ActiveSurfaceHostProps) {
  const surfaceDescriptor = activeInstance
    ? resolveWorkspaceSurfaceDescriptor(activeInstance.workspaceKind)
    : null;
  // Settings opens at General, and at Graphing when a 3D graph asks for its controls.
  const settingsShown = surfaceDescriptor?.pageKind === SETTINGS_PAGE_WORKSPACE_KIND;
  const [settingsAt, setSettingsAt] = useState<{ category: SettingsCategoryId; shown: boolean }>({ category: 'general', shown: settingsShown });
  if (settingsAt.shown !== settingsShown) setSettingsAt({ category: settingsShown ? settingsAt.category : 'general', shown: settingsShown });
  const threeControls = useMemo(() => ({ setting: settings.graph3dControls, onChangeControls: () => {
    setSettingsAt({ category: 'graphing', shown: false }); onOpenSettings();
  } }), [onOpenSettings, settings.graph3dControls]);
  const axisUnits = useMemo(() => ({ units: settings.graphAxes, onChange: (graphAxes: AxisUnits) => onPatchSettings({ graphAxes }) }), [onPatchSettings, settings.graphAxes]);
  const graphSpace = useMemo(() => ({ last: settings.graphSpace, onChoose: (space: GraphSpaceV1) => onPatchSettings({ graphSpace: space }),
    horizonLine: settings.graphHorizonLine, onHorizonLine: (graphHorizonLine: boolean) => onPatchSettings({ graphHorizonLine }) }), [onPatchSettings, settings.graphHorizonLine, settings.graphSpace]);
  const pageSurfaceStyle = {
    '--math-scale': `${settings.mathScale / 100}`,
    '--result-scale': `${settings.resultScale / 100}`,
  } as CSSProperties;
  const pageSurfaceClassName =
    `active-surface active-surface--page${settings.highContrast ? ' is-high-contrast' : ''}`;

  if (!surfaceDescriptor) {
    return null;
  }

  if (surfaceDescriptor.pageKind === 'new-integration' && activeInstance && newIntegrationRuntime) {
    return <section className={pageSurfaceClassName} data-surface-kind="new-integration" data-testid="active-surface-page" style={pageSurfaceStyle}>
      <PageSurfaceSuspense label="Integration"><NewIntegrationPage key={activeInstance.id} instance={activeInstance} runtime={newIntegrationRuntime} /></PageSurfaceSuspense>
    </section>;
  }

  if (surfaceDescriptor.pageKind === 'new-equation' && activeInstance && newEquationRuntime) {
    return <section className={pageSurfaceClassName} data-surface-kind="new-equation" data-testid="active-surface-page" style={pageSurfaceStyle}>
      <PageSurfaceSuspense label="New Equation"><NewEquationPage key={activeInstance.id} instance={activeInstance} runtime={newEquationRuntime}
        hiddenRules={settings.equationHiddenRules} onHiddenRulesChange={(equationHiddenRules) => onPatchSettings({ equationHiddenRules })} /></PageSurfaceSuspense>
    </section>;
  }

  if (surfaceDescriptor.pageKind === SETTINGS_PAGE_WORKSPACE_KIND) {
    return (
      <section
        className={`${pageSurfaceClassName} active-surface--settings`}
        data-surface-kind="settings"
        data-testid="active-surface-page"
        style={pageSurfaceStyle}
      >
        <PageSurfaceSuspense label="Settings">
          <SettingsPage
            initialCategoryId={settingsAt.category}
            settings={settings}
            onPatch={onPatchSettings}
            closedTabCount={closedTabCount}
            onClearHistory={onResetHistory}
            onForgetClosedTabs={onForgetClosedTabs}
            onResetCalculatorMemory={onResetCalculatorMemory}
          />
        </PageSurfaceSuspense>
      </section>
    );
  }

  if (surfaceDescriptor.pageKind === HISTORY_PAGE_WORKSPACE_KIND) {
    return (
      <section
        className={`${pageSurfaceClassName} active-surface--history`}
        data-surface-kind="history"
        data-testid="active-surface-page"
        style={pageSurfaceStyle}
      >
        <PageSurfaceSuspense label="History">
          <HistoryPage
            history={history}
            historyNotationMode={settings.historyPageNotationMode}
            modeLabels={modeLabels}
            onCopyResult={onCopyResult}
            onDelete={onDeleteHistoryEntry}
            onDeleteSelected={onDeleteSelectedHistoryEntries}
            onReplay={onReplayHistoryEntry}
            onReplayInNewTab={onReplayHistoryEntry}
            symbolicDisplayPrefs={symbolicDisplayPrefs}
          />
        </PageSurfaceSuspense>
      </section>
    );
  }

  if (surfaceDescriptor.pageKind === GUIDE_PAGE_WORKSPACE_KIND) {
    return (
      <section
        className={`${pageSurfaceClassName} active-surface--guide`}
        data-surface-kind="guide"
        data-testid="active-surface-page"
        style={pageSurfaceStyle}
      >
        <PageSurfaceSuspense label="Guide"><GuidePage guide={guide} /></PageSurfaceSuspense>
      </section>
    );
  }

  if (surfaceDescriptor.pageKind === NOTEBOOK_PAGE_WORKSPACE_KIND && activeInstance) {
    return (
      <section
        className={`${pageSurfaceClassName} active-surface--notebook`}
        data-surface-kind="notebook"
        data-testid="active-surface-page"
        style={pageSurfaceStyle}
      >
        <PageSurfaceSuspense label="Notebook">
          <NotebookPage
            instanceId={activeInstance.id}
            onOpenMathInTool={onOpenNotebookMathInTool}
            onUpdateSurfaceState={onUpdateNotebookSurfaceState}
            preferences={settings.notebook}
            surfaceState={activeInstance.surfaceState}
          />
        </PageSurfaceSuspense>
      </section>
    );
  }

  if (surfaceDescriptor.pageKind === GRAPHING_PAGE_WORKSPACE_KIND && activeInstance) {
    const workspaceContext = workspaceInstanceRuntimeContext(activeInstance);
    if (!workspaceContext) {
      return (
        <section
          className={`${pageSurfaceClassName} active-surface--graphing`}
          data-surface-kind="graphing"
          data-testid="active-surface-page"
          style={pageSurfaceStyle}
        >
          <div className="graph-page-load-failure" role="alert">
            Graphing could not validate this workspace session.
          </div>
        </section>
      );
    }
    return (
      <section
        className={`${pageSurfaceClassName} active-surface--graphing`}
        data-surface-kind="graphing"
        data-testid="active-surface-page"
        style={pageSurfaceStyle}
      >
        <Suspense fallback={<div className="graph-page-loading">Loading Graphing…</div>}>
          <GraphSpaceContext value={graphSpace}><GraphAxisUnitsContext value={axisUnits}><GraphThreeControlsContext value={threeControls}><GraphWorkspacePageHost
            key={activeInstance.id}
            gpuRendering={settings.graphGpuRendering}
            onUpdateSession={(state) => onUpdateGraphSurfaceState(activeInstance.id, state)}
            {...(onOpenGraphTab ? { onOpenGraphTab } : {})}
            session={activeInstance.surfaceState}
            workspaceContext={workspaceContext}
          /></GraphThreeControlsContext></GraphAxisUnitsContext></GraphSpaceContext>
        </Suspense>
      </section>
    );
  }

  return null;
}
