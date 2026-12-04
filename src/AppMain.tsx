import { useNewPageRuntimes } from './app/runtime/useNewPageRuntimes';
import {
  lazy, Suspense,
  useCallback,
  useEffect,
  useEffectEvent,
  useMemo,
  useRef,
  useState,
  useTransition,
} from 'react';
import { flushSync } from 'react-dom';
import type { MathfieldElement } from 'mathlive';
import { MathNotationProvider } from './components/MathNotationContext';
import { LanguageProvider } from './lib/language/language-context';
import { ActiveSurfaceHost } from './app/shell/ActiveSurfaceHost';
import { CompartmentErrorBoundary } from './app/shell/CompartmentErrorBoundary';
import { DisplayPanel } from './app/shell/DisplayPanel';
import { formulaViewerSourceContextForWorkspaceInstance } from './app/runtime/formula-viewer-source-context';
import { KeypadPanel } from './app/shell/KeypadPanel';
import { LauncherWorkspace } from './app/shell/LauncherWorkspace';
import { MenuInspectorPanel } from './app/shell/MenuInspectorPanel';
import { ModeStrip } from './app/shell/ModeStrip';
import { SideSurfaceHost } from './app/shell/SideSurfaceHost';
import { SoftMenu } from './app/shell/SoftMenu';
import { WorkspaceTabs } from './app/shell/WorkspaceTabs';
import { requestWorkspaceCreateMenu } from './app/shell/workspaceCreateMenu';
import { isShellModeAvailable, unavailableModeNotice } from './lib/workspaces/availability';
import {
  GUIDE_PAGE_WORKSPACE_KIND,
  HISTORY_PAGE_WORKSPACE_KIND,
  SETTINGS_PAGE_WORKSPACE_KIND,
} from './app/runtime/app-page-workspaces';
import { useQuickInspectorPolicy } from './app/runtime/useQuickInspectorPolicy';
import { resolveWorkspaceCompartment } from './app/shell/workspaceCompartment';
import { useSideSurfaceRuntime, type SideSurfacePresentation } from './app/runtime/useSideSurfaceRuntime';
import { useNativeUiScale } from './app/runtime/useNativeUiScale';
import {
  useAppPersistenceDirtySignal,
  useAppPersistenceRuntime,
} from './app/runtime/useAppPersistenceRuntime';
import { useHistoryDisplayRuntime } from './app/runtime/useHistoryDisplayRuntime';
import { useLauncherRuntime } from './app/runtime/useLauncherRuntime';
import { useShellFocusRuntime } from './app/runtime/useShellFocusRuntime';
import { useActiveWorkspaceRuntimeStatus } from './app/runtime/useActiveWorkspaceRuntimeStatus';
import { useWorkspaceInstancesRuntime, useWorkspaceRuntimeContextGetters } from './app/runtime/useWorkspaceInstancesRuntime';
import { useWorkspaceTabsShellRuntime } from './app/runtime/useWorkspaceTabsShellRuntime';
import {
  USER_VISIBLE_OOE_TICKET_CAPABILITY_IDS,
  useDisplayRuntimeStatus,
} from './app/runtime/useDisplayRuntimeStatus';
import { useGuideRuntime } from './app/runtime/useGuideRuntime';
import { useDormantCalculusRuntime } from './app/runtime/dormant/useDormantCalculusRuntime';
import {
  blurLatexEditorTarget,
  executeLatexEditorCommand,
  insertLatexIntoEditor,
} from './app/runtime/editorTargets';
import { EditorAnalysisControlProvider } from './lib/editor/editor-analysis-control-provider';
import { EDITOR_ANALYSIS_MAX_LATEX_LENGTH } from './lib/editor/editor-analysis-runtime';
import { useEditorAnalysis } from './lib/editor/use-editor-analysis';
import {
  getCalculusMenuEntryByHotkey,
  getCalculusSoftActions,
} from './lib/calculus/workspace/navigation';
import { trimHarmlessTrailingMathSpacing } from './lib/input/input-canonicalization';
import { getCalculusProvenanceBadge } from './lib/calculus/workspace/ui';
import {
  getCalculusDerivativeStrategyBadges,
  getCalculusStrategyBadge,
} from './lib/calculus/calculus-strategy';
import {
  isCalculusMode,
} from './lib/calculus/calculus-identity';
import { setNumericOutputSettings } from './lib/display/numeric-output';
import type { MathClipboardSurface } from './lib/clipboard';
import { copyDisplayResultWithDeps } from './app/logic/displayClipboard';
import { copyCanonicalMathWithDeps } from './app/logic/clipboardPipeline';
import { pasteIntoEditorWithDeps } from './app/logic/expressionRouting';
import { insertStarterLimitPiecewiseTemplate } from './app/logic/calculusPiecewiseTemplateLoader';
import { resolveCanonicalResultForConsumer } from './lib/result-contract/consumer';
import { copyableGuideExampleLatex } from './lib/guide/examples';
import {
  LAUNCHER_SOFT_ACTIONS,
  createLauncherStateForMode,
  openLauncherCategory,
} from './lib/navigation/launcher';
import {
  KEYPAD_ROWS,
  MODE_LABELS,
  SOFT_MENU_BY_MODE,
  getWorkspaceKeypadRows,
  resolveKeypadButtonForLayer,
  type KeypadButton,
  type KeypadLayer,
} from './lib/navigation/menu';
import {
  createKeyboardContext,
} from './lib/virtual-keyboard/capabilities';
import { buildVirtualKeyboardLayouts } from './lib/virtual-keyboard/layouts';
import { isAnyFormTarget } from './app/logic/appUtils';
import { namedVariableEditorLatex } from './lib/algebra/named-variable';
import { executePrimaryActionWithDeps } from './app/logic/primaryActionRouter';
import { handleSoftActionWithDeps } from './app/logic/softActionRouter';
import { handleKeypadWithDeps } from './app/logic/keypadRouter';
import { handleWindowKeydownWithDeps } from './app/logic/windowKeyRouter';
import { launchWorkspaceEntryFromLauncher } from './app/logic/launcherWorkspaceActions';
import { launchGuideExampleDestination } from './app/logic/guideExampleLaunchActions';
import { createModeGuideOpeners } from './app/logic/modeGuideRouting';
import {
  DEFAULT_SETTINGS,
  type CalculusResultOrigin,
  type CalculusScreen,
  type CanonicalRuntimeActionV1,
  type GuideExample,
  type ModeId,
  type PeriodicFamilyInfo,
  type Settings,
  type SettingsPatch,
  type StoredVariableValue,
  type VariableSubstitutionSnapshot,
} from './types/calculator';
import { formatMathTextForDisplay, getDisplayLatex, latexToVisibleText } from './lib/display/math-notation';
import type { NotebookWorkspaceTarget } from './lib/notebook/types';
const CalculusWorkspace = lazy(() =>
  import('./app/workspaces/CalculusWorkspace').then((module) => ({
    default: module.CalculusWorkspace,
  })),
);
const GuideWorkspace = lazy(() =>
  import('./app/workspaces/GuideWorkspace').then((module) => ({
    default: module.GuideWorkspace,
  })),
);
const HistoryPanel = lazy(() =>
  import('./components/HistoryPanel').then((module) => ({
    default: module.HistoryPanel,
  })),
);
const OoeDiagnosticsPanel = lazy(() =>
  import('./components/OoeDiagnosticsPanel').then((module) => ({
    default: module.OoeDiagnosticsPanel,
  })),
);
const SettingsPanel = lazy(() =>
  import('./components/SettingsPanel').then((module) => ({
    default: module.SettingsPanel,
  })),
);
const VariablesPanel = lazy(() =>
  import('./components/VariablesPanel').then((module) => ({
    default: module.VariablesPanel,
  })),
);
function LazyWorkspaceFallback() {
  return (
    <section className="workspace-panel">
      <div className="editor-card">
        <p>Loading workspace...</p>
      </div>
    </section>
  );
}

function LazySideSurfaceFallback() {
  return (
    <div className="side-panel">
      <p>Loading panel...</p>
    </div>
  );
}

function getPeriodicStopReasonText(reason: PeriodicFamilyInfo['structuredStopReason'] | undefined) {
  if (!reason) {
    return '';
  }

  if (reason === 'second-periodic-parameter') {
    return 'Exact closure stops here because the next bounded reduction would introduce a second independent periodic parameter.';
  }
  if (reason === 'multi-parameter-periodic-family') {
    return 'Exact closure stops here because the remaining nested periodic family would require multiple independent periodic parameters.';
  }
  if (reason === 'periodic-depth-cap') {
    return 'Exact closure stops here because this bounded milestone stops after three periodic reduction steps.';
  }
  if (reason === 'unmerged-periodic-branches') {
    return 'Exact closure stops here because the remaining bounded periodic branches could not be merged into one exact family.';
  }
  if (reason === 'outside-principal-range') {
    return 'Exact closure stops here because the remaining branches fall outside the usable principal range.';
  }
  return 'Exact closure stops here because finishing the remaining sawtooth branches would require broader principal-range pruning than this milestone allows.';
}

export default function App() {
  const showModeTabs = import.meta.env.DEV && import.meta.env.VITE_SHOW_MODE_TABS === '1';
  const ooeDiagnosticsEnabled =
    import.meta.env.DEV && import.meta.env.VITE_SHOW_OOE_DIAGNOSTICS === '1';
  const [currentMode, setCurrentMode] = useState<ModeId>('calculate');
  const [appNotice, setAppNotice] = useState<string | null>(null);
  const workspaceInstancesRuntime = useWorkspaceInstancesRuntime();
  const [settings, setSettings] = useState<Settings>(DEFAULT_SETTINGS);
  const { newIntegrationRuntime, newEquationRuntime } = useNewPageRuntimes(workspaceInstancesRuntime, settings);
  const [keypadLayer, setKeypadLayer] = useState<KeypadLayer>('base');
  const [keypadMomentaryLayer, setKeypadMomentaryLayer] = useState<KeypadLayer | null>(null);
  const [keypadLayerLocked, setKeypadLayerLocked] = useState(false);
  const effectiveKeypadLayer = keypadMomentaryLayer ?? keypadLayer;
  const [replayVariableSubstitutions, setReplayVariableSubstitutions] =
    useState<{
      mode: ModeId;
      inputLatex: string;
      substitutions: VariableSubstitutionSnapshot[];
    } | null>(null);
  const currentModeRef = useRef<ModeId>('calculate');
  currentModeRef.current = currentMode;
  const {
    getActiveWorkspaceInstanceRuntimeContextForRuntime,
    getWorkspaceInstancesForRuntime,
    isWorkspaceInstanceOpenForRuntime,
  } = useWorkspaceRuntimeContextGetters(workspaceInstancesRuntime);
  const [, startTransition] = useTransition();
  const [previousNonGuideMode, setPreviousNonGuideMode] = useState<Exclude<ModeId, 'guide'>>('calculate');
  const restartEditorAnalysisRef = useRef<(() => void) | null>(null);
  const requestEditorRestart = useCallback(() => {
    restartEditorAnalysisRef.current?.();
  }, []);
  const {
    activeRuntimeState: activeWorkspaceRuntimeState,
    clipboardNotice,
    editorAnalysisControl,
    editorAnalysisStopped,
    editorRuntimeStatusOverride,
    lastRuntimeElapsedMs,
    restoreRuntimeState: restoreWorkspaceRuntimeState,
    setClipboardNotice,
    setEditorAnalysisGeneration,
    setEditorAnalysisStopped,
    setEditorRuntimeStatusOverride,
    setLastRuntimeElapsedMs,
  } = useActiveWorkspaceRuntimeStatus({
    activeInstance: workspaceInstancesRuntime.activeInstance,
    restartEditorAnalysis: requestEditorRestart,
    updateInstanceRuntimeState: workspaceInstancesRuntime.updateInstanceRuntimeState,
  });

  const mainFieldRef = useRef<MathfieldElement | null>(null);
  const activeFieldRef = useRef<MathfieldElement | null>(null);
  const guideMenuPanelRef = useRef<HTMLDivElement | null>(null);
  const guideSearchInputRef = useRef<HTMLInputElement | null>(null);
  const appStageRef = useRef<HTMLDivElement | null>(null);
  const calculatorShellRef = useRef<HTMLDivElement | null>(null);
  const openCalculusScreenRef = useRef<(screen: CalculusScreen) => void>(() => {});
  const createWorkspaceKindTabRef = useRef<((mode: ModeId) => void) | null>(null);
  const openGuidePageTabRef = useRef<(() => void) | null>(null);
  const openGuidePageTab = useCallback(() => {
    openGuidePageTabRef.current?.();
  }, []);
  const resetCalculusRuntimeRef = useRef<() => void>(() => {});
  const resetGuideRuntimeRef = useRef<() => void>(() => {});

  const {
    appFrameStyle,
    calculatorShellStyle,
    closeHistoryPanel,
    closeLeftInspector,
    closeOoeDiagnosticsPanel,
    closeSettingsPanel,
    closeSideSurface,
    closeVariablesPanel,
    historyOpen,
    leftInspectorHostStyle,
    leftInspectorOutboardOpen,
    leftInspectorOverlayOpen,
    leftInspectorSide,
    leftInspectorSurface,
    ooeDiagnosticsOpen,
    openLeftMenuInspector,
    settingsOpen,
    sideSurface,
    sideSurfaceHostStyle,
    sideSurfaceOutboardOpen,
    sideSurfaceOverlayOpen,
    sideSurfacePresentation,
    sideSurfaceSide,
    toggleHistoryPanel: toggleHistoryPanelBase,
    toggleOoeDiagnosticsPanel,
    toggleSettingsPanel,
    toggleVariablesPanel: toggleVariablesPanelBase,
    variablesOpen,
  } = useSideSurfaceRuntime({
    appStageRef,
    calculatorShellRef,
    mathScale: settings.mathScale,
    resultScale: settings.resultScale,
  });
  useNativeUiScale(settings.uiScale, (uiScale) => patchSettings({ uiScale }));
  const quickInspectorPolicy = useQuickInspectorPolicy({
    activeWorkspaceKind: workspaceInstancesRuntime.activeInstance?.workspaceKind ?? null,
    closeLeftInspector,
    closeSideSurface,
    historyOpen,
    leftInspectorOutboardOpen,
    leftInspectorOverlayOpen,
    leftInspectorSurface,
    ooeDiagnosticsOpen,
    settingsOpen,
    sideSurface,
    sideSurfaceOutboardOpen,
    sideSurfaceOverlayOpen,
    variablesOpen,
  });

  const {
    activeLauncherCategory,
    activeLauncherLeafId,
    closeLauncher,
    goBackInLauncher,
    isLauncherOpen,
    launchLauncherApp,
    launcherCategories,
    launcherState,
    moveCurrentLauncherSelection,
    openLauncher,
    openLauncherCategoryById,
    openLauncherDigit,
    openSelectedLauncherEntry,
    selectedLauncherApp,
    selectedLauncherCategory,
    setLauncherState,
  } = useLauncherRuntime({
    currentMode,
    onCloseHistoryPanel: closeHistoryPanel,
    previousNonGuideMode,
    onLaunchApp: (entry) => launchWorkspaceEntryFromLauncher(entry, {
      openNewIntegration: newIntegrationRuntime.open,
      openNewEquation: newEquationRuntime.open,
    }),
  });

  const {
    ansLatex,
    buildHistoryDisplayMemoryFragment,
    captureDisplayState,
    commitOutcome,
    deleteHistoryEntryById,
    discardPendingHistoryTicket,
    discardPendingHistoryTicketsForWorkspaceInstance,
    displayOutcome,
    getPendingRuntimeStatus,
    history,
    markPendingHistoryTicketsForWorkspaceInstanceAsStopping,
    pendingHistoryTickets,
    replayHistoryEntry,
    replayHistoryEntryInNewTab,
    reservePendingHistoryTicket,
    resetHistory,
    resetHistoryDisplayMemory,
    restoreDisplayState,
    restoreHistoryDisplayMemorySnapshot,
    restoreLoadedHistory,
    setDisplayOutcome,
    stopPendingHistoryTicket,
    stopPendingRuntimeTicket,
  } = useHistoryDisplayRuntime({
    closeHistoryPanel,
    currentCalculusHistoryContext: () => currentCalculusHistoryContext(),
    getReplayVariableSubstitutions: () => replayVariableSubstitutions,
    getActiveWorkspaceInstanceRuntimeContext: getActiveWorkspaceInstanceRuntimeContextForRuntime,
    historyEnabled: settings.historyEnabled,
    settings,
    isWorkspaceInstanceOpen: isWorkspaceInstanceOpenForRuntime,
    restoreCalculusHistoryEntry: (entry) => restoreCalculusHistoryEntry(entry),
    routeToModeDestination,
    routeToModeDestinationInNewTab,
    setClipboardNotice,
    setLauncherSurfaceApp: () => {
      setLauncherState((currentLauncherState) => ({
        ...currentLauncherState,
        surface: 'app',
      }));
    },
    setMode,
    setReplayVariableSubstitutions,
    setRuntimeElapsedMs: setLastRuntimeElapsedMs,
    setRuntimeStatusOverride: setEditorRuntimeStatusOverride,
    updateWorkspaceInstanceDisplayState: workspaceInstancesRuntime.updateInstanceDisplayState,
    updateWorkspaceInstanceRuntimeState: workspaceInstancesRuntime.updateInstanceRuntimeState,
  });

  const {
    clearAllStoredVariables,
    clearStoredVariable,
    hydrated,
    markCalculatorMemoryDirty,
    persistModeSelection,
    resetCalculatorMemory,
    runtimeLabel,
    setStoredVariable,
    variableMemory,
  } = useAppPersistenceRuntime({
    buildHistoryDisplayMemoryFragment,
    resetCalculusRuntime: () => resetCalculusRuntimeRef.current(),
    resetGuideRuntime: () => resetGuideRuntimeRef.current(),
    resetHistoryDisplayMemory,
    restoreHistoryDisplayMemorySnapshot,
    restoreLoadedHistory,
    setClipboardNotice,
    showAppNotice: setAppNotice,
    setCurrentMode,
    setPreviousNonGuideMode,
    setSettings,
    settings,
  });

  const calculusRuntime = useDormantCalculusRuntime({
    ansLatex,
    commitOutcome,
    currentMode,
    currentModeRef,
    discardHistoryTicket: discardPendingHistoryTicket,
    getActiveWorkspaceInstanceRuntimeContext: getActiveWorkspaceInstanceRuntimeContextForRuntime,
    getWorkspaceInstances: getWorkspaceInstancesForRuntime,
    isLauncherOpen,
    openLauncher,
    replayVariableSubstitutions,
    reserveHistoryTicket: reservePendingHistoryTicket,
    settings,
    setDisplayOutcome,
    setRuntimeStatusOverride: setEditorRuntimeStatusOverride,
    startTransition,
    storedVariables: variableMemory,
    clearReplayVariableSubstitutions: () => setReplayVariableSubstitutions(null),
  });
  const {
    calculusMenuEntries,
    calculusMenuFooterText,
    calculusMenuSelection,
    calculusRouteMeta,
    calculusMainEditorActive,
    calculusMainEditorLatex,
    calculusMainEditorVariable,
    calculusScreen,
    calculusWorkbenchExpression,
    calculusDefiniteIntegral,
    calculusDefiniteLowerRef,
    calculusFiniteLimit,
    calculusFiniteLimitFieldRef,
    calculusFiniteLimitTargetRef,
    calculusIndefiniteIntegral,
    calculusInfiniteLimit,
    calculusInfiniteLimitFieldRef,
    calculusLimit,
    calculusImproperIntegral,
    calculusImproperLowerRef,
    calculusMenuPanelRef,
    applyCalculusSeed,
    captureCalculusSurfaceState,
    currentCalculusHistoryContext,
    currentCalculusMenuIndex,
    derivativePointValueRef,
    derivativePointWorkbench,
    derivativeWorkbench,
    firstOrderOdeLhsFieldRef,
    firstOrderOdeRhsFieldRef,
    firstOrderOdeState,
    goBackInCalculus, implicitDerivativeState,
    isCalculusMenuOpen,
    maclaurinFieldRef,
    maclaurinState,
    moveCurrentCalculusMenuSelection,
    numericIvpFieldRef,
    numericIvpState,
    numericIvpX0Ref,
    openCalculusParentOrHome,
    openCalculusScreen,
    openSelectedCalculusMenuEntry,
    partialDerivativeFieldRef,
    partialDerivativeState,
    resetCalculusRuntime,
    resetCurrentCalculusScreen,
    restoreCalculusSurfaceState,
    restoreCalculusHistoryEntry,
    runCalculusAction,
    secondOrderA2Ref,
    secondOrderOdeForcingFieldRef,
    secondOrderOdeState,
    selectedCalculusMenuEntry,
    setCalculusDefiniteIntegral,
    setCalculusFiniteLimit,
    setCalculusImproperIntegral,
    setCalculusMainEditorLatex,
    setCalculusIndefiniteIntegral,
    setCalculusInfiniteLimit,
    setCurrentCalculusMenuIndex,
    setDerivativePointWorkbench,
    setDerivativeWorkbench,
    setFirstOrderOdeState, setImplicitDerivativeState,
    setMaclaurinState,
    setNumericIvpState,
    setPartialDerivativeState,
    setSecondOrderOdeState,
    setTaylorState,
    taylorCenterRef,
    taylorFieldRef,
    taylorState,
  } = calculusRuntime;
  openCalculusScreenRef.current = openCalculusScreen;
  resetCalculusRuntimeRef.current = resetCalculusRuntime;





  function prepareLauncherInspectorState() {
    setLauncherState({
      ...createLauncherStateForMode(
        currentMode,
        previousNonGuideMode,
        launcherCategories,
        activeLauncherLeafId,
      ),
      surface: 'app',
    });
  }

  function openMenuInspector() {
    closeLauncher();
    prepareLauncherInspectorState();
    openLeftMenuInspector();
  }

  function openInspectorCategoryById(
    categoryId: Parameters<typeof openLauncherCategoryById>[0],
    preferredLeafId?: Parameters<typeof openLauncherCategoryById>[1],
  ) {
    setLauncherState({
      ...openLauncherCategory(categoryId, launcherCategories, preferredLeafId),
      surface: 'app',
    });
  }

  function launchInspectorApp(
    entry: Parameters<typeof launchLauncherApp>[0],
    intent: Parameters<typeof launchLauncherApp>[1],
  ) {
    closeLeftInspector();
    launchLauncherApp(entry, intent);
  }

  const symbolicDisplayPrefs = {
    symbolicDisplayMode: settings.symbolicDisplayMode,
    flattenNestedRootsWhenSafe: settings.flattenNestedRootsWhenSafe,
  } as const;
  const guideEnabledCapabilities = createKeyboardContext('calculate').enabledCapabilities;
  const guideRuntime = useGuideRuntime({
    closeHistoryPanel,
    closeLauncher,
    currentMode,
    enabledCapabilities: guideEnabledCapabilities,
    openGuidePage: openGuidePageTab,
    openLauncher,
    setMode,
  });
  const {
    activeGuideHomeEntries,
    currentGuideSelectionIndex,
    goBackInGuide,
    guideArticle,
    guideListEntries,
    guideModeRef,
    guideRoute,
    guideRouteMeta,
    guideSearchQuery,
    guideSelection,
    guideSoftMenu,
    moveCurrentGuideSelection,
    openGuideArticle,
    openGuideHome,
    openGuideMode,
    openGuideRoute,
    openSelectedGuideEntry,
    resetGuideRuntime,
    selectedGuideExample,
    selectedGuideListEntry,
    setCurrentGuideSelectionIndex,
    setGuideQuery,
  } = guideRuntime;
  resetGuideRuntimeRef.current = resetGuideRuntime;

  const { createWorkspaceKindTab, retargetActiveWorkspaceKind, workspaceTabsRuntime } = useWorkspaceTabsShellRuntime({
    commitVisibleModeSelection,
    currentMode,
    discardPendingHistoryTicketsForWorkspaceInstance,
    markPendingHistoryTicketsForWorkspaceInstanceAsStopping,
    pendingHistoryTickets,
    setEditorRuntimeStatusOverride,
    workspaceInstances: workspaceInstancesRuntime,
    display: { ansLatex, captureDisplayState, displayOutcome, replayVariableSubstitutions, restoreDisplayState },
    runtime: {
      activeRuntimeState: activeWorkspaceRuntimeState,
      restoreRuntimeState: restoreWorkspaceRuntimeState,
    },
    calculus: { captureSurfaceState: captureCalculusSurfaceState, restoreSurfaceState: restoreCalculusSurfaceState },
  });
  createWorkspaceKindTabRef.current = createWorkspaceKindTab;
  openGuidePageTabRef.current = () =>
    workspaceTabsRuntime.onOpenAppPageTab(GUIDE_PAGE_WORKSPACE_KIND);
  const displayHeaderLabel =
    isLauncherOpen
      ? 'Menu'
      : isCalculusMode(currentMode)
        ? 'Calculus'
        : MODE_LABELS[currentMode];
  const displayInputLatex =
    !isLauncherOpen && isCalculusMode(currentMode)
      ? (calculusMainEditorActive ? calculusMainEditorLatex : calculusWorkbenchExpression)
      : '';
  const previewAnalysis = useEditorAnalysis<string>({
    source: displayInputLatex,
    initialValue: '',
    analysisKey: `${currentMode}:${calculusScreen}`,
    analyze: trimHarmlessTrailingMathSpacing,
    controlState: editorAnalysisControl,
    ooe: {
      lane: 'previewRender',
      contextKey: `${currentMode}:${displayHeaderLabel}`,
    },
  });
  const deferredDisplayLatex = previewAnalysis.value;
  const displayResultAuthority = useMemo(() => {
    if (!displayOutcome || displayOutcome.kind === 'prompt') return undefined;
    const resolution = resolveCanonicalResultForConsumer(displayOutcome);
    return resolution.ok ? resolution : undefined;
  }, [displayOutcome]);
  const displayResultMetadata = displayResultAuthority?.semantics.metadata;
  const displayMathLatex = displayResultAuthority?.presentation.primaryLatex;
  const activeSoftMenu = isLauncherOpen
    ? LAUNCHER_SOFT_ACTIONS
    : currentMode === 'guide'
      ? guideSoftMenu
    : isCalculusMode(currentMode) ? getCalculusSoftActions(calculusScreen)
      : SOFT_MENU_BY_MODE[currentMode] ?? [];
  const keypadRows = useMemo(
    () => getWorkspaceKeypadRows(KEYPAD_ROWS, {
      mode: currentMode,
      calculusScreen,
    }),
    [currentMode, calculusScreen],
  );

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

  const calculatorMemoryDirtyInputs = useMemo(() => ({
    ansLatex,
    calculusDefiniteIntegral,
    calculusFiniteLimit,
    calculusImproperIntegral,
    calculusIndefiniteIntegral,
    calculusInfiniteLimit,
    calculusLimit,
    calculusMenuSelection,
    calculusScreen,
    currentMode,
    derivativePointWorkbench,
    derivativeWorkbench,
    displayOutcome,
    firstOrderOdeState,
    guideRoute,
    guideSelection,
    history,
    implicitDerivativeState,
    maclaurinState,
    numericIvpState,
    partialDerivativeState,
    previousNonGuideMode,
    secondOrderOdeState,
    settings,
    taylorState,
    variableMemory,
  }), [
    ansLatex,
    calculusDefiniteIntegral,
    calculusFiniteLimit,
    calculusImproperIntegral,
    calculusIndefiniteIntegral,
    calculusInfiniteLimit,
    calculusLimit,
    calculusMenuSelection,
    calculusScreen,
    currentMode,
    derivativePointWorkbench,
    derivativeWorkbench,
    displayOutcome,
    firstOrderOdeState,
    guideRoute,
    guideSelection,
    history,
    implicitDerivativeState,
    maclaurinState,
    numericIvpState,
    partialDerivativeState,
    previousNonGuideMode,
    secondOrderOdeState,
    settings,
    taylorState,
    variableMemory,
  ]);
  useAppPersistenceDirtySignal({
    dirtySignal: calculatorMemoryDirtyInputs,
    hydrated,
    markDirty: markCalculatorMemoryDirty,
  });

  function patchSettings(patch: SettingsPatch) {
    setSettings((currentSettings) => ({
      ...currentSettings,
      ...patch,
    }));
  }

  function insertStoredVariable(entry: StoredVariableValue) {
    insertLatex(namedVariableEditorLatex(entry.name));
  }

  function toggleHistoryPanel() {
    if (isLauncherOpen || currentMode === 'guide') {
      return;
    }

    toggleHistoryPanelBase();
  }

  function toggleVariablesPanel() {
    if (isLauncherOpen || currentMode === 'guide') {
      return;
    }

    toggleVariablesPanelBase();
  }

  useShellFocusRuntime({
    activeFieldRef,
    calculusRouteMeta,
    calculusScreen,
    calculusFiniteLimitFieldRef,
    calculusInfiniteLimitFieldRef,
    calculusMenuPanelRef,
    currentMode,
    firstOrderOdeLhsFieldRef,
    guideMenuPanelRef,
    guideRouteMeta,
    guideSearchInputRef,
    historyOpen,
    isLauncherOpen,
    maclaurinFieldRef,
    mainFieldRef,
    numericIvpFieldRef,
    partialDerivativeFieldRef,
    secondOrderA2Ref,
    sideSurfaceOverlayOpen,
    taylorFieldRef,
  });

  function exitGuide() {
    setMode(previousNonGuideMode);
  }

  function launchGuideExample(example: GuideExample | undefined) {
    launchGuideExampleDestination(example, {
      applyCalculusSeed,
      clearDisplayOutcome: () => setDisplayOutcome(null),
      closeHistoryPanel,
      closeLauncher,
      openCalculusScreen,
      routeToModeDestination,
      setClipboardNotice,
    });
  }

  const { openCalculusGuideForScreen } = createModeGuideOpeners({
    calculusScreen,
    openGuideArticle,
    openGuidePage: openGuidePageTab,
    openGuideRoute,
    setMode: (mode) => setMode(mode),
  });

  function activeExpressionLatex() {
    if (isLauncherOpen || !isCalculusMode(currentMode) || isCalculusMenuOpen) {
      return '';
    }

    return calculusWorkbenchExpression;
  }

  function activeResultEditorLatex() {
    return displayResultAuthority?.presentation.primaryLatex ?? '';
  }

  function activeResultCopyText() {
    if (displayResultAuthority) {
      const visibleLines: string[] = [];
      const exactLatex = displayResultAuthority.presentation.primaryLatex;
      const approxText = displayResultAuthority.presentation.approximations?.primary;
      const hasPrimaryApproxResult = displayResultAuthority.presentation.outcomeKind === 'success' && !exactLatex
        && Boolean(approxText) && (displayResultMetadata?.solutionKind === 'approximate-numeric'
          || displayResultMetadata?.resultOrigin === 'numeric-fallback');

      if (settings.outputStyle !== 'decimal' && exactLatex) {
        visibleLines.push(settings.mathNotationDisplay === 'plainText'
          ? latexToVisibleText(exactLatex, settings.mathNotationDisplay, symbolicDisplayPrefs)
          : getDisplayLatex(exactLatex, symbolicDisplayPrefs));
      }

      if ((settings.outputStyle !== 'exact' || hasPrimaryApproxResult) && approxText) {
        visibleLines.push(
          formatMathTextForDisplay(approxText, settings.mathNotationDisplay),
        );
      }

      return visibleLines.join('\n').trim();
    }

    return '';
  }

  async function copyText(
    text: string,
    successNotice: string,
    surface: MathClipboardSurface = currentMode === 'guide' ? 'guide' : 'workspace-expression',
  ) {
    await copyCanonicalMathWithDeps({
      canonicalLatex: text,
      successNotice,
      surface,
      setClipboardNotice,
      ...(surface === 'history' || surface === 'formula-viewer' ? {} : { mode: currentMode }),
    });
  }

  async function copyActiveResult() {
    await copyDisplayResultWithDeps({
      displayOutcome,
      visibleText: activeResultCopyText(),
      currentMode,
      setClipboardNotice,
    });
  }

  /**
   * Notebook's "Open in tool". An Equation target opens the Menu, where New Equation starts; every other target names a
   * calculator-shell workspace being rebuilt and is refused with its notice (G1 STRIP1, 2026-12-04).
   */
  function openNotebookMathInTool(target: NotebookWorkspaceTarget) {
    if (target === 'equation') {
      requestWorkspaceCreateMenu();
      return;
    }

    refuseUnavailableMode(target);
  }

  /** The shell's "load into editor" action: Calculate is gone, so it is refused with Calculate's notice. */
  function loadLatexIntoEditor() {
    refuseUnavailableMode('calculate');
  }

  function focusCalculusMainEditor() { mainFieldRef.current?.focus?.(); activeFieldRef.current = mainFieldRef.current; setClipboardNotice('Calculus editor focused'); }

  function editActiveExpression() {
    if (calculusMainEditorActive) {
      focusCalculusMainEditor();
      return;
    }

    loadLatexIntoEditor();
  }

  /**
   * A result's follow-up action. Sending to Equation opens the Menu, where New Equation starts; every other target is a
   * workspace being rebuilt and is refused with its notice (G1 STRIP1, 2026-12-04).
   */
  function triggerDisplayOutcomeAction(action: CanonicalRuntimeActionV1) {
    if (action.kind === 'send' && action.target === 'equation') {
      requestWorkspaceCreateMenu();
      return;
    }

    refuseUnavailableMode(action.kind === 'send' ? action.target : action.mode);
  }

  async function pasteIntoEditor() {
    await pasteIntoEditorWithDeps({
      isLauncherOpen,
      currentMode,
      activeFieldRef,
      setClipboardNotice,
      loadLatexIntoEditor,
      screenHint: isCalculusMode(currentMode) ? calculusScreen : 'standard',
    });
  }

  /** Retired workspaces cannot be opened by any route (launcher, Guide, hotkeys, mode strip); a notice says why. */
  function refuseUnavailableMode(mode: ModeId) {
    if (isShellModeAvailable(mode)) return false;
    setAppNotice(unavailableModeNotice(MODE_LABELS[mode]));
    return true;
  }

  function commitVisibleModeSelection(mode: ModeId) {
    if (mode === 'labs' || refuseUnavailableMode(mode)) {
      return;
    }
    if (mode !== 'guide') {
      setPreviousNonGuideMode(mode);
    } else {
      closeHistoryPanel();
    }
    setCurrentMode(mode);
    setDisplayOutcome((currentOutcome) => (currentOutcome?.kind === 'prompt' ? null : currentOutcome));
    void persistModeSelection(mode);
  }

  function setMode(mode: ModeId) {
    if (mode === 'labs' || refuseUnavailableMode(mode)) {
      return;
    }
    retargetActiveWorkspaceKind(mode);
    commitVisibleModeSelection(mode);
  }

  function routeToModeDestination(mode: ModeId, applyDestination: () => void) {
    if (mode === 'labs' || refuseUnavailableMode(mode)) {
      return false;
    }

    flushSync(() => {
      setMode(mode);
    });
    applyDestination();
    return true;
  }

  function routeToModeDestinationInNewTab(mode: ModeId, applyDestination: () => void) {
    if (mode === 'guide' || mode === 'labs' || refuseUnavailableMode(mode)) {
      return false;
    }

    const createWorkspaceKindTab = createWorkspaceKindTabRef.current;
    if (!createWorkspaceKindTab) {
      return false;
    }

    flushSync(() => {
      createWorkspaceKindTab(mode);
      commitVisibleModeSelection(mode);
    });
    applyDestination();
    return true;
  }

  function insertLatex(latex: string) {
    insertLatexIntoEditor(activeFieldRef, mainFieldRef, isCalculusMode(currentMode) && latex === '(' ? '\\left(#0\\right)' : latex);
  }

  function clearCurrentMode() {
    if (isLauncherOpen) {
      closeLauncher();
      return;
    }

    if (currentMode === 'guide') {
      goBackInGuide();
    } else if (isCalculusMode(currentMode)) {
      resetCurrentCalculusScreen();
    }

    setDisplayOutcome(null);
  }

  function executePrimaryAction() {
    executePrimaryActionWithDeps({
      isLauncherOpen,
      currentMode,
      guideRouteScreen: guideRoute.screen,
      isCalculusMenuOpen,
      openSelectedLauncherEntry,
      launchGuideExample: () => launchGuideExample(selectedGuideExample),
      openSelectedGuideEntry,
      openSelectedCalculusMenuEntry,
      runCalculusAction,
    });
  }

  function requestActivePendingRuntimeStop() {
    return stopPendingRuntimeTicket(
      USER_VISIBLE_OOE_TICKET_CAPABILITY_IDS,
      {
        workspaceInstanceId: workspaceInstancesRuntime.activeInstanceId,
        workspaceInstanceRevision:
          workspaceInstancesRuntime.activeInstance?.navigationRevision,
      },
    );
  }

  function stopEditorAnalysis() {
    setEditorAnalysisStopped(true);
    if (requestActivePendingRuntimeStop()) {
      setEditorRuntimeStatusOverride(null);
      return;
    }

    setEditorRuntimeStatusOverride('Editor analysis stopped');
  }

  function resumeEditorAnalysis() {
    setEditorRuntimeStatusOverride(null);
    setEditorAnalysisStopped(false);
    setEditorAnalysisGeneration((currentGeneration) => currentGeneration + 1);
  }

  function clearActiveEditorDraft() {
    if (isLauncherOpen || currentMode === 'guide' || currentMode === 'labs') {
      return;
    }

    setDisplayOutcome(null);
  }

  function restartEditorAnalysis() {
    requestActivePendingRuntimeStop();
    clearActiveEditorDraft();
    resumeEditorAnalysis();
    setEditorRuntimeStatusOverride('Editor restarted');
  }

  restartEditorAnalysisRef.current = restartEditorAnalysis;

  function runEditorPrimaryAction() {
    resumeEditorAnalysis();
    executePrimaryAction();
  }

  function selectKeypadLayer(layer: KeypadLayer) {
    setKeypadMomentaryLayer(null);
    setKeypadLayer((currentLayer) =>
      currentLayer === layer && layer !== 'base' ? 'base' : layer,
    );
  }

  function toggleKeypadLayerLock() {
    setKeypadLayerLocked((currentLocked) => !currentLocked);
  }

  function physicalModifierLayer(key: string): KeypadLayer | null {
    if (key === 'Shift') {
      return 'shift';
    }
    if (key === 'Alt' || key === 'AltGraph') {
      return 'alpha';
    }
    if (key === 'Control') {
      return 'ctrl';
    }
    return null;
  }

  function handleSoftAction(actionId: string) {
    handleSoftActionWithDeps({
      actionId,
      isLauncherOpen,
      currentMode,
      toggleHistoryOpen: toggleHistoryPanel,
      clearCurrentMode,
      openSelectedLauncherEntry,
      closeLauncher,
      openSelectedGuideEntry,
      openGuideSearch: () => openGuideRoute({
        screen: 'search',
        query: guideRoute.screen === 'search' ? guideRoute.query : '',
      }),
      openGuideSymbols: () => openGuideRoute({ screen: 'symbolLookup', query: '' }),
      openGuideModes: () => openGuideRoute({ screen: 'modeGuide' }),
      copyGuideExample: () => {
        void copyText(copyableGuideExampleLatex(selectedGuideExample), 'Example copied', 'guide');
      },
      loadGuideExample: () => launchGuideExample(selectedGuideExample),
      goBackInGuide,
      exitGuide,
      openSelectedCalculusMenuEntry,
      openCalculusGuideForScreen,
      goBackInCalculus,
      runCalculusAction,
      loadCalculusToEditor: () => calculusMainEditorActive ? focusCalculusMainEditor() : loadLatexIntoEditor(),
      openCalculusParentOrHome,
    });
  }

  function handleKeypad(button: KeypadButton) {
    const routedButton = resolveKeypadButtonForLayer(button, effectiveKeypadLayer);
    handleKeypadWithDeps({
      button: routedButton,
      isLauncherOpen,
      currentMode,
      isCalculusMenuOpen,
      handleLauncherDigit: openLauncherDigit,
      goBackInLauncher,
      moveCurrentLauncherSelection,
      openSelectedLauncherEntry,
      openGuideDigitEntry: (digit) => {
        if (
          guideRoute.screen === 'home'
          || guideRoute.screen === 'domain'
          || guideRoute.screen === 'modeGuide'
        ) {
          const matchedEntry = guideListEntries.find((entry) => entry.hotkey === digit);
          if (matchedEntry) {
            openGuideRoute(matchedEntry.route);
          }
        }
      },
      openGuideSearch: () => openGuideRoute({
        screen: 'search',
        query: guideRoute.screen === 'search' ? guideRoute.query : '',
      }),
      goBackInGuide,
      moveCurrentGuideSelection,
      executePrimaryAction,
      toggleHistoryOpen: toggleHistoryPanel,
      openCalculusMenuDigitEntry: (digit) => {
        const entry = getCalculusMenuEntryByHotkey(calculusScreen, digit);
        if (entry) {
          openCalculusScreen(entry.target);
        }
      },
      goBackInCalculus,
      moveCurrentCalculusMenuSelection,
      openSelectedCalculusMenuEntry,
      clearCurrentMode,
      insertLatex,
      insertLimitPiecewiseTemplate: () => insertStarterLimitPiecewiseTemplate(setCalculusMainEditorLatex, setEditorRuntimeStatusOverride),
      deleteBackward: () => executeLatexEditorCommand(activeFieldRef, mainFieldRef, 'deleteBackward'),
      moveToPreviousChar: () => executeLatexEditorCommand(activeFieldRef, mainFieldRef, 'moveToPreviousChar'),
      moveToNextChar: () => executeLatexEditorCommand(activeFieldRef, mainFieldRef, 'moveToNextChar'),
      openLauncher: openMenuInspector,
    });
    if (!keypadLayerLocked && !keypadMomentaryLayer && keypadLayer !== 'base') {
      setKeypadLayer('base');
    }
  }

  const handleWindowKeydown = useEffectEvent((event: KeyboardEvent) => {
    const modifierLayer = physicalModifierLayer(event.key);
    if (modifierLayer) {
      return;
    }

    if (event.key === 'Escape' && (effectiveKeypadLayer !== 'base' || keypadLayerLocked)) {
      event.preventDefault();
      setKeypadMomentaryLayer(null);
      setKeypadLayer('base');
      setKeypadLayerLocked(false);
      return;
    }

    handleWindowKeydownWithDeps({
      event,
      isLauncherOpen,
      launcherState,
      launcherCategories,
      activeLauncherLeafId,
      activeLauncherCategory,
      currentMode,
      showModeTabs,
      settingsOpen,
      historyOpen,
      variablesOpen,
      guideRoute,
      guideListEntries,
      selectedGuideExample,
      calculusScreen,
      isCalculusMenuOpen,
      openGuideHome,
      toggleSettingsPanel,
      goBackInLauncher,
      openSelectedLauncherEntry,
      openLauncherCategoryById,
      launchLauncherApp,
      moveCurrentLauncherSelection,
      closeSettingsPanel,
      closeHistoryPanel,
      closeVariablesPanel,
      openGuideRoute,
      openSelectedGuideEntry,
      openLauncher: openMenuInspector,
      openCalculusScreen,
      setMode,
      moveCurrentCalculusMenuSelection,
      openSelectedCalculusMenuEntry,
      moveCurrentGuideSelection,
      launchGuideExample,
      executePrimaryAction,
      blurActiveEditor: () => blurLatexEditorTarget(activeFieldRef),
    });
  });

  const handleWindowModifierKeydown = useEffectEvent((event: KeyboardEvent) => {
    const modifierLayer = physicalModifierLayer(event.key);
    if (isAnyFormTarget(event.target) || !modifierLayer) return;

    event.preventDefault();
    event.stopPropagation();
    setKeypadMomentaryLayer(modifierLayer);
  });

  const handleWindowModifierKeyup = useEffectEvent((event: KeyboardEvent) => {
    if (isAnyFormTarget(event.target) || !physicalModifierLayer(event.key)) return;

    event.preventDefault();
    event.stopPropagation();
    setKeypadMomentaryLayer(null);
  });

  const handleWindowKeyup = useEffectEvent((event: KeyboardEvent) => {
    if (physicalModifierLayer(event.key)) {
      return;
    }
  });

  useEffect(() => {
    window.addEventListener('keydown', handleWindowModifierKeydown, true);
    window.addEventListener('keyup', handleWindowModifierKeyup, true);
    window.addEventListener('keydown', handleWindowKeydown);
    window.addEventListener('keyup', handleWindowKeyup);
    return () => {
      window.removeEventListener('keydown', handleWindowModifierKeydown, true);
      window.removeEventListener('keyup', handleWindowModifierKeyup, true);
      window.removeEventListener('keydown', handleWindowKeydown);
      window.removeEventListener('keyup', handleWindowKeyup);
    };
  }, []);

  const calculusProvenanceBadge =
    isCalculusMode(currentMode) && !isCalculusMenuOpen && displayResultAuthority?.presentation.outcomeKind === 'success'
      ? getCalculusProvenanceBadge(displayResultMetadata?.resultOrigin as CalculusResultOrigin | undefined)
      : undefined;
  const calculusResultBadges =
    isCalculusMode(currentMode) && !isCalculusMenuOpen && displayResultAuthority?.presentation.outcomeKind === 'success'
      ? ['Calculus']
      : [];
  const calculusStrategyBadge =
    displayResultAuthority?.presentation.outcomeKind === 'success'
      ? getCalculusStrategyBadge(displayResultMetadata?.calculusStrategy)
      : undefined;
  const calculusDerivativeStrategyBadges =
    displayResultAuthority?.presentation.outcomeKind === 'success'
      ? getCalculusDerivativeStrategyBadges(displayResultMetadata?.calculusDerivativeStrategies)
      : [];
  const displayResultBadges = [
    ...calculusResultBadges.map((badge) => ({
      label: badge,
      className: 'equation-badge',
    })),
    ...(calculusProvenanceBadge
      ? [{
          label: calculusProvenanceBadge.label,
          className: `calculus-provenance-badge is-${calculusProvenanceBadge.variant}`,
        }]
      : []),
    ...(calculusStrategyBadge
      ? [{
          label: calculusStrategyBadge.label,
          className: 'equation-badge',
        }]
      : []),
    ...calculusDerivativeStrategyBadges.map((badge) => ({
      label: badge.label,
      className: 'equation-badge',
    })),
    ...((displayResultMetadata?.transformBadges ?? []).map((badge) => ({
      label: badge,
      className: 'equation-badge',
    }))),
    ...((displayResultMetadata?.solveBadges ?? []).map((badge) => ({
      label: badge,
      className: 'equation-origin-badge',
    }))),
    ...((displayResultMetadata?.plannerBadges ?? []).map((badge) => ({
      label: badge,
      className: badge === 'Hard Stop' ? 'equation-origin-badge' : 'equation-badge',
    }))),
  ];
  const activeEditorAnalysisStatuses = [
    displayInputLatex ? previewAnalysis.status : null,
  ];
  const activeOoeRuntimeStatus = getPendingRuntimeStatus(
    USER_VISIBLE_OOE_TICKET_CAPABILITY_IDS,
    {
      workspaceInstanceId: workspaceInstancesRuntime.activeInstanceId,
      workspaceInstanceRevision:
        workspaceInstancesRuntime.activeInstance?.navigationRevision,
    },
  );
  const {
    activeRuntimeStatusLabel: activeOoeRuntimeStatusLabel,
    editorRuntimeStopDisabled,
    readyRuntimeStatusLabel,
  } = useDisplayRuntimeStatus({
    activeRuntimeStatus: activeOoeRuntimeStatus,
    editorAnalysisStopped,
    lastRuntimeElapsedMs,
  });
  const editorAnalysisStatusLabel = editorRuntimeStatusOverride
    ?? activeOoeRuntimeStatusLabel
    ?? (editorAnalysisStopped
      ? 'Editor analysis stopped'
      : displayInputLatex.length > EDITOR_ANALYSIS_MAX_LATEX_LENGTH
        ? 'Large input paused'
        : activeEditorAnalysisStatuses.includes('error')
          ? 'Editor analysis error'
        : activeEditorAnalysisStatuses.includes('guarded')
          ? 'Large input paused'
        : activeEditorAnalysisStatuses.includes('analyzing')
          ? 'Analyzing editor'
          : readyRuntimeStatusLabel);
  const showEditorRuntimeControls = !isLauncherOpen && currentMode !== 'guide';
  const calculusCoreGuideArticleId =
    calculusScreen === 'indefiniteIntegral'
      || calculusScreen === 'definiteIntegral'
      || calculusScreen === 'improperIntegral'
      || calculusScreen === 'finiteLimit'
      || calculusScreen === 'infiniteLimit'
      ? 'calculus-integrals-limits'
      : null;
  const calculusKeyboardLayouts = buildVirtualKeyboardLayouts(createKeyboardContext('calculus'));
  const activeWorkspaceCompartment = resolveWorkspaceCompartment(currentMode, isLauncherOpen);
  const activeWorkspaceBoundaryKey = isLauncherOpen
    ? 'launcher'
    : `${activeWorkspaceCompartment.compartmentId}:${currentMode}`;

  const copyCalculusWorkbenchExpression = () =>
    void copyText(calculusWorkbenchExpression, 'Expression copied');

  function renderActiveSideSurface(surface: string, presentation: SideSurfacePresentation) {
    if (surface === 'settings') {
      return (
        <SettingsPanel
          presentation={presentation}
          settings={settings}
          onClose={closeSettingsPanel}
          onOpenFullPage={() => workspaceTabsRuntime.onOpenAppPageTab(SETTINGS_PAGE_WORKSPACE_KIND)}
          onPatch={patchSettings}
          onClearHistory={resetHistory}
          onResetCalculatorMemory={resetCalculatorMemory}
        />
      );
    }

    if (surface === 'history') {
      return (
        <HistoryPanel
          presentation={presentation}
          history={history} pendingHistory={pendingHistoryTickets}
          modeLabels={MODE_LABELS}
          notationMode={settings.historyInspectorNotationMode}
          onClear={resetHistory}
          onClose={closeHistoryPanel}
          onDelete={deleteHistoryEntryById}
          onOpenFullPage={() => workspaceTabsRuntime.onOpenAppPageTab(HISTORY_PAGE_WORKSPACE_KIND)}
          onReplay={replayHistoryEntry}
          onStopPending={stopPendingHistoryTicket}
          symbolicDisplayPrefs={symbolicDisplayPrefs}
        />
      );
    }

    if (surface === 'variables') {
      return (
        <VariablesPanel
          presentation={presentation}
          variables={variableMemory}
          onClose={closeVariablesPanel}
          onSet={setStoredVariable}
          onInsert={insertStoredVariable}
          onClear={clearStoredVariable}
          onClearAll={clearAllStoredVariables}
        />
      );
    }

    if (surface === 'ooeDiagnostics' && ooeDiagnosticsEnabled) {
      return (
        <OoeDiagnosticsPanel
          presentation={presentation}
          onClose={closeOoeDiagnosticsPanel}
        />
      );
    }

    return null;
  }

  function renderActiveLeftInspector(surface: string, presentation: SideSurfacePresentation) {
    if (surface === 'menu') {
      return (
        <MenuInspectorPanel
          presentation={presentation}
          launcherState={launcherState}
          launcherCategories={launcherCategories}
          activeLauncherCategory={activeLauncherCategory}
          activeLauncherLeafId={activeLauncherLeafId}
          onClose={closeLeftInspector}
          onOpenCategory={openInspectorCategoryById}
          onLaunchApp={launchInspectorApp}
          onSetLauncherState={setLauncherState}
        />
      );
    }

    return null;
  }

  return (
    <MathNotationProvider
      notationMode={settings.mathNotationDisplay}
      displayPrefs={symbolicDisplayPrefs}
    >
      <LanguageProvider languageCode={settings.languageCode}>
      <EditorAnalysisControlProvider value={editorAnalysisControl}>
      <div className="app-shell" lang={settings.languageCode}>
      <div
        className="app-stage"
        data-testid="app-stage"
        data-side-surface={quickInspectorPolicy.effectiveSideSurface === 'none' ? undefined : quickInspectorPolicy.effectiveSideSurface}
        data-side-surface-presentation={
          quickInspectorPolicy.effectiveSideSurface === 'none' ? 'none' : sideSurfacePresentation
        }
        ref={appStageRef}
      >
      <div
        className="app-frame"
        data-testid="app-frame"
        style={appFrameStyle}
      >
        <WorkspaceTabs {...workspaceTabsRuntime} onOpenNewIntegration={newIntegrationRuntime.open} />
        {appNotice ? (
          <div className="app-notice" role="status" data-testid="app-notice">
            <span>{appNotice}</span>
            <button type="button" onClick={() => setAppNotice(null)}>Dismiss</button>
          </div>
        ) : null}
        <ActiveSurfaceHost
          newIntegrationRuntime={newIntegrationRuntime} newEquationRuntime={newEquationRuntime} activeInstance={workspaceInstancesRuntime.activeInstance}
          guide={{
            article: guideArticle ?? null,
            currentSelectionIndex: currentGuideSelectionIndex,
            homeEntryCount: activeGuideHomeEntries.length,
            listEntries: guideListEntries,
            menuPanelRef: guideMenuPanelRef,
            modeRef: guideModeRef ?? null,
            onCopyGuideExample: (example) =>
              void copyText(copyableGuideExampleLatex(example), 'Example copied', 'guide'),
            onLaunchGuideExample: launchGuideExample,
            onOpenGuideRoute: openGuideRoute,
            onSetCurrentSelectionIndex: setCurrentGuideSelectionIndex,
            onSetGuideQuery: setGuideQuery,
            route: guideRoute,
            routeMeta: guideRouteMeta,
            searchInputRef: guideSearchInputRef,
            searchQuery: guideSearchQuery,
            selectedGuideListEntry,
          }}
          history={history} modeLabels={MODE_LABELS}
          onCopyResult={(latex, surface) => void copyText(latex, 'Result copied', surface)}
          onDeleteHistoryEntry={deleteHistoryEntryById} onDeleteSelectedHistoryEntries={(ids) => ids.forEach(deleteHistoryEntryById)}
          onFocusTab={workspaceTabsRuntime.onFocusTab}
          onOpenNotebookMathInTool={openNotebookMathInTool}
          onPatchSettings={patchSettings} onReplayHistoryEntry={replayHistoryEntry}
          onReplayHistoryEntryInNewTab={replayHistoryEntryInNewTab} onResetCalculatorMemory={resetCalculatorMemory}
          onUpdateGraphSurfaceState={workspaceInstancesRuntime.updateInstanceSurfaceState} onOpenGraphTab={workspaceInstancesRuntime.openGraphTab} onUpdateNotebookSurfaceState={workspaceInstancesRuntime.updateInstanceSurfaceState}
          onResetHistory={resetHistory} onStopPendingHistoryTicket={stopPendingHistoryTicket}
          pendingHistory={pendingHistoryTickets} settings={settings}
          renderCalculatorSurface={() => (
      <div
        className={`calculator-shell${settings.highContrast ? ' is-high-contrast' : ''}`}
        data-testid="calculator-shell"
        ref={calculatorShellRef}
        style={calculatorShellStyle}
      >
        <ModeStrip
          MODE_LABELS={MODE_LABELS}
          currentMode={currentMode}
          historyOpen={quickInspectorPolicy.effectiveHistoryOpen}
          isLauncherOpen={isLauncherOpen}
          ooeDiagnosticsEnabled={ooeDiagnosticsEnabled}
          ooeDiagnosticsOpen={quickInspectorPolicy.effectiveOoeDiagnosticsOpen}
          openCalculusScreen={openCalculusScreen}
          openGuideHome={openGuideHome}
          patchSettings={patchSettings}
          runtimeLabel={runtimeLabel}
          setMode={setMode}
          settings={settings}
          settingsOpen={quickInspectorPolicy.effectiveSettingsOpen}
          showModeTabs={showModeTabs}
          toggleHistoryPanel={toggleHistoryPanel}
          toggleOoeDiagnosticsPanel={toggleOoeDiagnosticsPanel}
          toggleSettingsPanel={toggleSettingsPanel}
          toggleVariablesPanel={toggleVariablesPanel}
          variablesOpen={quickInspectorPolicy.effectiveVariablesOpen}
        />
        <DisplayPanel
          activeExpressionLatex={activeExpressionLatex}
          activeFieldRef={activeFieldRef}
          activeLauncherCategory={activeLauncherCategory}
          activeResultCopyText={activeResultCopyText}
          activeResultEditorLatex={activeResultEditorLatex}
          calculusMainEditorActive={calculusMainEditorActive}
          calculusMainEditorLatex={calculusMainEditorLatex}
          calculusMainEditorVariable={calculusMainEditorVariable}
          calculusKeyboardLayouts={calculusKeyboardLayouts}
          calculusMenuFooterText={calculusMenuFooterText}
          calculusRouteMeta={calculusRouteMeta}
          calculusScreen={calculusScreen}
          clipboardNotice={clipboardNotice}
          copyActiveResult={copyActiveResult}
          copyText={copyText}
          copyableGuideExampleLatex={copyableGuideExampleLatex}
          currentMode={currentMode}
          deferredDisplayLatex={deferredDisplayLatex}
          derivativePointValueRef={derivativePointValueRef}
          derivativePointWorkbench={derivativePointWorkbench} derivativeWorkbench={derivativeWorkbench} implicitDerivativeState={implicitDerivativeState}
          displayHeaderLabel={displayHeaderLabel}
          displayMathLatex={displayMathLatex}
          displayOutcome={displayOutcome}
          displayResultBadges={displayResultBadges}
          editorAnalysisStatusLabel={editorAnalysisStatusLabel}
          editorAnalysisStopped={editorAnalysisStopped}
          editorRuntimeStopDisabled={editorRuntimeStopDisabled}
          editActiveExpression={editActiveExpression}
          formulaViewerSourceContext={formulaViewerSourceContextForWorkspaceInstance(workspaceInstancesRuntime.activeInstance)}
          getPeriodicStopReasonText={getPeriodicStopReasonText}
          guideArticle={guideArticle}
          guideModeRef={guideModeRef}
          guideRoute={guideRoute}
          guideRouteMeta={guideRouteMeta}
          guideSearchInputRef={guideSearchInputRef}
          guideSearchQuery={guideSearchQuery}
          hydrated={hydrated}
          isCalculusMenuOpen={isCalculusMenuOpen}
          isLauncherOpen={isLauncherOpen}
          launchGuideExample={launchGuideExample}
          launcherState={launcherState}
          loadLatexIntoEditor={loadLatexIntoEditor}
          mainFieldRef={mainFieldRef}
          onOpenFormulaViewer={workspaceTabsRuntime.onOpenFormulaViewerTab}
          onRestartEditorAnalysis={restartEditorAnalysis}
          onRunEditor={runEditorPrimaryAction}
          onStopEditorAnalysis={stopEditorAnalysis}
          openPromptTarget={requestWorkspaceCreateMenu}
          pasteIntoEditor={pasteIntoEditor}
          selectedCalculusMenuEntry={selectedCalculusMenuEntry}
          selectedGuideExample={selectedGuideExample}
          selectedGuideListEntry={selectedGuideListEntry}
          selectedLauncherApp={selectedLauncherApp}
          selectedLauncherCategory={selectedLauncherCategory}
          setCalculusMainEditorLatex={setCalculusMainEditorLatex}
          setDerivativePointWorkbench={setDerivativePointWorkbench} setDerivativeWorkbench={setDerivativeWorkbench} setImplicitDerivativeState={setImplicitDerivativeState}
          setGuideQuery={setGuideQuery}
          settings={settings}
          showEditorRuntimeControls={showEditorRuntimeControls}
          partialDerivativeState={partialDerivativeState}
          setPartialDerivativeState={setPartialDerivativeState}
          symbolicDisplayPrefs={symbolicDisplayPrefs}
          triggerDisplayOutcomeAction={triggerDisplayOutcomeAction}
          variableMemory={variableMemory}
        />
        <SoftMenu actions={activeSoftMenu} onAction={handleSoftAction} />
        <main className="workspace">
          <div className="mode-workspace">
            <CompartmentErrorBoundary
              key={activeWorkspaceBoundaryKey}
              compartmentId={activeWorkspaceCompartment.compartmentId}
              compartmentLabel={activeWorkspaceCompartment.compartmentLabel}
              surfaceLabel={activeWorkspaceCompartment.surfaceLabel}
            >
              <Suspense fallback={<LazyWorkspaceFallback />}>
              {isLauncherOpen ? (
                <LauncherWorkspace
                  launcherState={launcherState}
                  launcherCategories={launcherCategories}
                  activeLauncherCategory={activeLauncherCategory}
                  activeLauncherLeafId={activeLauncherLeafId}
                  onOpenCategory={openLauncherCategoryById}
                  onLaunchApp={launchLauncherApp}
                  onSetLauncherState={setLauncherState}
                />
              ) : null}

            {!isLauncherOpen && isCalculusMode(currentMode) ? (
              <CalculusWorkspace
                screen={calculusScreen}
                isMenuOpen={isCalculusMenuOpen}
                routeMeta={calculusRouteMeta}
                coreGuideArticleId={calculusCoreGuideArticleId}
                menuPanelRef={calculusMenuPanelRef}
                menuEntries={calculusMenuEntries}
                menuSelection={currentCalculusMenuIndex}
                menuFooterText={calculusMenuFooterText}
                onOpenScreen={openCalculusScreen}
                onSetMenuSelection={setCurrentCalculusMenuIndex}
                onOpenGuideArticle={openGuideArticle}
                onOpenGuideMode={() => openGuideMode('calculus')}
                onLoadWorkbenchToEditor={loadLatexIntoEditor}
                onCopyWorkbenchExpression={copyCalculusWorkbenchExpression}
                onRegisterActiveField={(field) => {
                  activeFieldRef.current = field;
                }}
                keyboardLayouts={calculusKeyboardLayouts}
                workbenchLatex={calculusWorkbenchExpression}
                derivativePointValueRef={derivativePointValueRef}
                derivativeWorkbench={derivativeWorkbench}
                setDerivativeWorkbench={setDerivativeWorkbench}
                calculusFiniteLimitFieldRef={calculusFiniteLimitFieldRef}
                calculusInfiniteLimitFieldRef={calculusInfiniteLimitFieldRef}
                maclaurinFieldRef={maclaurinFieldRef}
                taylorFieldRef={taylorFieldRef}
                partialDerivativeFieldRef={partialDerivativeFieldRef}
                firstOrderOdeLhsFieldRef={firstOrderOdeLhsFieldRef}
                firstOrderOdeRhsFieldRef={firstOrderOdeRhsFieldRef}
                secondOrderOdeForcingFieldRef={secondOrderOdeForcingFieldRef}
                numericIvpFieldRef={numericIvpFieldRef}
                calculusDefiniteLowerRef={calculusDefiniteLowerRef}
                calculusImproperLowerRef={calculusImproperLowerRef}
                calculusFiniteLimitTargetRef={calculusFiniteLimitTargetRef}
                taylorCenterRef={taylorCenterRef}
                secondOrderA2Ref={secondOrderA2Ref}
                numericIvpX0Ref={numericIvpX0Ref}
                derivativePointWorkbench={derivativePointWorkbench}
                setDerivativePointWorkbench={setDerivativePointWorkbench}
                calculusIndefiniteIntegral={calculusIndefiniteIntegral} setCalculusIndefiniteIntegral={setCalculusIndefiniteIntegral}
                calculusDefiniteIntegral={calculusDefiniteIntegral} setCalculusDefiniteIntegral={setCalculusDefiniteIntegral}
                calculusImproperIntegral={calculusImproperIntegral} setCalculusImproperIntegral={setCalculusImproperIntegral}
                calculusFiniteLimit={calculusFiniteLimit}
                setCalculusFiniteLimit={setCalculusFiniteLimit}
                calculusInfiniteLimit={calculusInfiniteLimit}
                setCalculusInfiniteLimit={setCalculusInfiniteLimit}
                maclaurinState={maclaurinState}
                setMaclaurinState={setMaclaurinState}
                taylorState={taylorState}
                setTaylorState={setTaylorState}
                partialDerivativeState={partialDerivativeState}
                setPartialDerivativeState={setPartialDerivativeState}
                firstOrderOdeState={firstOrderOdeState}
                setFirstOrderOdeState={setFirstOrderOdeState}
                secondOrderOdeState={secondOrderOdeState}
                setSecondOrderOdeState={setSecondOrderOdeState}
                numericIvpState={numericIvpState}
                setNumericIvpState={setNumericIvpState}
                variableMemory={variableMemory}
              />
            ) : null}

            {!isLauncherOpen && currentMode === 'guide' ? (
              <GuideWorkspace
                route={guideRoute}
                routeMeta={guideRouteMeta}
                listEntries={guideListEntries}
                currentSelectionIndex={currentGuideSelectionIndex}
                homeEntryCount={activeGuideHomeEntries.length}
                searchInputRef={guideSearchInputRef}
                menuPanelRef={guideMenuPanelRef}
                searchQuery={guideSearchQuery}
                article={guideArticle ?? null}
                modeRef={guideModeRef ?? null}
                onOpenGuideRoute={openGuideRoute}
                onSetCurrentSelectionIndex={setCurrentGuideSelectionIndex}
                onSetGuideQuery={setGuideQuery}
                onLaunchGuideExample={launchGuideExample}
                onCopyGuideExample={(example) => void copyText(copyableGuideExampleLatex(example), 'Example copied', 'guide')}
              />
            ) : null}

              </Suspense>
            </CompartmentErrorBoundary>
          </div>
        </main>
        <KeypadPanel
          rows={keypadRows}
          activeLayer={effectiveKeypadLayer}
          layerLocked={keypadLayerLocked}
          onKeypad={handleKeypad}
          onSelectLayer={selectKeypadLayer}
          onToggleLayerLock={toggleKeypadLayerLock}
        />
      </div>
          )}
          symbolicDisplayPrefs={symbolicDisplayPrefs}
          workspaceInstances={workspaceInstancesRuntime.workspaceInstances}
        />
      </div>

        <Suspense fallback={<LazySideSurfaceFallback />}>
          <SideSurfaceHost
            sideSurface={quickInspectorPolicy.effectiveLeftInspectorSurface}
            side={leftInspectorSide}
            hostStyle={leftInspectorHostStyle}
            outboardOpen={quickInspectorPolicy.effectiveLeftInspectorOutboardOpen}
            overlayOpen={quickInspectorPolicy.effectiveLeftInspectorOverlayOpen}
            onClose={closeLeftInspector}
            renderSurface={renderActiveLeftInspector}
          />
          <SideSurfaceHost
            sideSurface={quickInspectorPolicy.effectiveSideSurface}
            side={sideSurfaceSide}
            hostStyle={sideSurfaceHostStyle}
            outboardOpen={quickInspectorPolicy.effectiveSideSurfaceOutboardOpen}
            overlayOpen={quickInspectorPolicy.effectiveSideSurfaceOverlayOpen}
            onClose={closeSideSurface}
            renderSurface={renderActiveSideSurface}
          />
        </Suspense>
      </div>
      </div>
      </EditorAnalysisControlProvider>
      </LanguageProvider>
    </MathNotationProvider>
  );
}
