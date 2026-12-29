// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { useCallback, useEffect, useMemo, useState } from 'react';
import { Tips } from './components/Tips';
import { MathNotationProvider } from './components/MathNotationContext';
import { LanguageProvider } from './lib/language/language-context';
import { ActiveSurfaceHost } from './app/shell/ActiveSurfaceHost';
import { WorkspaceTabs } from './app/shell/WorkspaceTabs';
import { DesktopUpdateNotice } from './app/shell/offline/DesktopUpdateNotice';
import { OfflineUpdateNotice } from './app/shell/offline/OfflineUpdateNotice';
import { requestWorkspaceCreateMenu } from './app/shell/workspaceCreateMenu';
import { unavailableModeNotice } from './lib/workspaces/availability';
import { useNewPageRuntimes } from './app/runtime/useNewPageRuntimes';
import { useNativeUiScale } from './app/runtime/useNativeUiScale';
import { useAppPersistenceRuntime } from './app/runtime/useAppPersistenceRuntime';
import { useHistoryRuntime } from './app/runtime/useHistoryRuntime';
import { launchGuideExample } from './app/runtime/guide-examples';
import { useGuideRuntime } from './app/runtime/useGuideRuntime';
import { GUIDE_PAGE_WORKSPACE_KIND, SETTINGS_PAGE_WORKSPACE_KIND } from './app/runtime/app-page-workspaces';
import { guideLiveStore } from './app/workspaces/guide/live-graph-store';
import { useWorkspaceInstancesRuntime } from './app/runtime/useWorkspaceInstancesRuntime';
import { useTabSession } from './app/runtime/useTabSession';
import { currentTabSession } from './app/runtime/tab-session-window';
import { useWorkspaceTabsRuntime } from './app/runtime/useWorkspaceTabsRuntime';
import { EditorAnalysisControlProvider } from './lib/editor/editor-analysis-control-provider';
import type { EditorAnalysisControlState } from './lib/editor/editor-analysis-control';
import { setNumericOutputSettings } from './lib/display/numeric-output';
import type { MathClipboardSurface } from './lib/clipboard';
import { copyCanonicalMathWithDeps } from './app/logic/clipboardPipeline';
import { copyableGuideExampleLatex } from './lib/guide/examples';
import { MODE_LABELS } from './lib/navigation/menu';
import { ACTIVE_CAPABILITIES } from './lib/virtual-keyboard/capabilities';
import {
  DEFAULT_SETTINGS,
  type HistoryEntry,
  type ModeId,
  type Settings,
  type SettingsPatch,
} from './types/calculator';
import type { NotebookWorkspaceTarget } from './lib/notebook/types';

/** How long a short notice (a copy, a deletion) stays up. */
const TRANSIENT_NOTICE_MS = 1800;

const GUIDE_ENABLED_CAPABILITIES = ACTIVE_CAPABILITIES;

const startSavedTabs = () => currentTabSession().start();
const TABS_NOT_KEPT_NOTICE = 'This browser has no more room for your open tabs, so your newest changes are not kept for next time. Close tabs you no longer need.';

/**
 * The app: a strip of workspace tabs above the active page. Since OLD-CODE-REMOVAL (2026-12-04) every workspace is a
 * page (Equation, New Integration, Graphing, Notebook, Guide, History, Settings); the calculator shell,
 * its launcher and side panels, and old Calculus are gone. The tab strip's Menu (Ctrl+K) is the way in.
 */
export default function App() {
  const [settings, setSettings] = useState<Settings>(DEFAULT_SETTINGS);
  const [appNotice, setAppNotice] = useState<string | null>(null);
  const [transientNotice, setTransientNotice] = useState<string | null>(null);
  const [editorGeneration, setEditorGeneration] = useState(0);
  const workspaceInstancesRuntime = useWorkspaceInstancesRuntime({ startTabs: startSavedTabs });
  const { newIntegrationRuntime, newEquationRuntime } = useNewPageRuntimes(workspaceInstancesRuntime, settings);
  const workspaceTabsRuntime = useWorkspaceTabsRuntime({ workspaceInstances: workspaceInstancesRuntime });
  const { openAppPageInstance } = workspaceInstancesRuntime;
  const openSettings = useCallback(() => openAppPageInstance(SETTINGS_PAGE_WORKSPACE_KIND), [openAppPageInstance]);
  const guideRuntime = useGuideRuntime({ enabledCapabilities: GUIDE_ENABLED_CAPABILITIES });
  // Practice in the Guide's live examples lasts while the Guide tab is open (GUIDE8).
  const guideTabOpen = workspaceInstancesRuntime.workspaceInstances
    .some((instance) => instance.workspaceKind === GUIDE_PAGE_WORKSPACE_KIND);
  useEffect(() => { if (!guideTabOpen) guideLiveStore.clear(); }, [guideTabOpen]);

  const notify = useCallback((notice: string) => setTransientNotice(notice), []);
  const { deleteHistoryEntryById, history, resetHistory, restoreLoadedHistory } = useHistoryRuntime({ notify });
  const { hydrated, resetCalculatorMemory } = useAppPersistenceRuntime({
    history,
    notify,
    restoreLoadedHistory,
    setSettings,
    settings,
    showAppNotice: setAppNotice,
  });

  const tellRoom = useCallback((fits: boolean) => setAppNotice(fits ? null : TABS_NOT_KEPT_NOTICE), []);
  useTabSession(workspaceInstancesRuntime.state, hydrated ? settings.rememberTabs : null, tellRoom);

  function patchSettings(patch: SettingsPatch) {
    setSettings((currentSettings) => ({
      ...currentSettings,
      ...patch,
    }));
  }

  useNativeUiScale(settings.uiScale, (uiScale) => patchSettings({ uiScale }));

  useEffect(() => {
    setNumericOutputSettings({
      approxDigits: settings.approxDigits,
      numericNotationMode: settings.numericNotationMode,
      scientificNotationStyle: settings.scientificNotationStyle,
    });
  }, [
    settings.approxDigits,
    settings.numericNotationMode,
    settings.scientificNotationStyle,
  ]);

  useEffect(() => {
    if (!transientNotice) {
      return undefined;
    }
    const timeoutId = window.setTimeout(() => setTransientNotice(null), TRANSIENT_NOTICE_MS);
    return () => window.clearTimeout(timeoutId);
  }, [transientNotice]);

  const restartEditor = useCallback(() => {
    setEditorGeneration((generation) => generation + 1);
  }, []);
  const editorAnalysisControl = useMemo<EditorAnalysisControlState>(() => ({
    generation: editorGeneration,
    restartEditor,
    stopped: false,
  }), [editorGeneration, restartEditor]);

  const symbolicDisplayPrefs = useMemo(() => ({
    symbolicDisplayMode: settings.symbolicDisplayMode,
    flattenNestedRootsWhenSafe: settings.flattenNestedRootsWhenSafe,
  }), [settings.flattenNestedRootsWhenSafe, settings.symbolicDisplayMode]);

  /** A workspace that is being rebuilt cannot be opened; a notice says why. */
  function refuseUnavailableMode(mode: ModeId) {
    setAppNotice(unavailableModeNotice(MODE_LABELS[mode]));
  }

  async function copyText(text: string, successNotice: string, surface: MathClipboardSurface) {
    await copyCanonicalMathWithDeps({
      canonicalLatex: text,
      successNotice,
      surface,
      setClipboardNotice: notify,
    });
  }

  /**
   * Notebook's "Open in tool". An Equation target opens the Menu, where New Equation starts; every other target names
   * a workspace being rebuilt and is refused with its notice (G1 STRIP1, 2026-12-04).
   */
  function openNotebookMathInTool(target: NotebookWorkspaceTarget) {
    if (target === 'equation') {
      requestWorkspaceCreateMenu();
      return;
    }
    refuseUnavailableMode(target);
  }

  /** Every History entry was made by a workspace that is being rebuilt, so replaying one shows its notice. */
  function replayHistoryEntry(entry: HistoryEntry) {
    refuseUnavailableMode(entry.mode);
  }

  return (
    <MathNotationProvider
      notationMode={settings.mathNotationDisplay}
      displayPrefs={symbolicDisplayPrefs}
    >
      <LanguageProvider languageCode={settings.languageCode}>
      <Tips />
      <EditorAnalysisControlProvider value={editorAnalysisControl}>
      <div className="app-shell" data-page={workspaceInstancesRuntime.activeInstance?.workspaceKind} lang={settings.languageCode}>
      <div className="app-stage" data-testid="app-stage">
      <div className="app-frame" data-testid="app-frame">
        <WorkspaceTabs {...workspaceTabsRuntime} onOpenNewIntegration={newIntegrationRuntime.open} />
        <OfflineUpdateNotice />
        <DesktopUpdateNotice settings={hydrated ? settings : null} onPatch={patchSettings} />
        {appNotice ? (
          <div className="app-notice" role="status" data-testid="app-notice">
            <span>{appNotice}</span>
            <button type="button" onClick={() => setAppNotice(null)}>Dismiss</button>
          </div>
        ) : null}
        {transientNotice ? (
          <div className="app-notice" role="status" data-testid="app-transient-notice">
            <span>{transientNotice}</span>
          </div>
        ) : null}
        <ActiveSurfaceHost
          newIntegrationRuntime={newIntegrationRuntime}
          newEquationRuntime={newEquationRuntime}
          activeInstance={workspaceInstancesRuntime.activeInstance}
          guide={{
            reader: guideRuntime.reader,
            onLaunch: example => void launchGuideExample(example, workspaceInstancesRuntime, newIntegrationRuntime.openDraft)
              .catch(() => notify('Could not open this example. Copy the input and check the workspace.')),
            article: guideRuntime.guideArticle ?? null,
            currentSelectionIndex: guideRuntime.currentGuideSelectionIndex,
            listEntries: guideRuntime.guideListEntries,
            onOpenGraphTab: workspaceInstancesRuntime.openGraphTab,
            onCopyGuideExample: (example) =>
              void copyText(copyableGuideExampleLatex(example), 'Example copied', 'guide'),
            onOpenGuideRoute: guideRuntime.openGuideRoute,
            onSetCurrentSelectionIndex: guideRuntime.setCurrentGuideSelectionIndex,
            onSetGuideQuery: guideRuntime.setGuideQuery,
            route: guideRuntime.guideRoute,
            routeMeta: guideRuntime.guideRouteMeta,
            searchQuery: guideRuntime.guideSearchQuery,
          }}
          history={history}
          modeLabels={MODE_LABELS}
          onCopyResult={(latex) => void copyText(latex, 'Result copied', 'history')}
          onDeleteHistoryEntry={deleteHistoryEntryById}
          onDeleteSelectedHistoryEntries={(ids) => ids.forEach(deleteHistoryEntryById)}
          onOpenGraphTab={workspaceInstancesRuntime.openGraphTab}
          onOpenNotebookMathInTool={openNotebookMathInTool}
          onOpenSettings={openSettings}
          onPatchSettings={patchSettings}
          onReplayHistoryEntry={replayHistoryEntry}
          onResetCalculatorMemory={resetCalculatorMemory}
          onResetHistory={resetHistory}
          closedTabCount={workspaceInstancesRuntime.closedTabs.length}
          onForgetClosedTabs={workspaceInstancesRuntime.forgetClosed}
          onUpdateGraphSurfaceState={workspaceInstancesRuntime.updateInstanceSurfaceState}
          onUpdateNotebookSurfaceState={workspaceInstancesRuntime.updateInstanceSurfaceState}
          settings={settings}
          symbolicDisplayPrefs={symbolicDisplayPrefs}
        />
      </div>
      </div>
      </div>
      </EditorAnalysisControlProvider>
      </LanguageProvider>
    </MathNotationProvider>
  );
}
