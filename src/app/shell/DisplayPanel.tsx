/* eslint-disable @typescript-eslint/no-explicit-any */
import { DisplayEditorSurface } from './display-panel/DisplayEditorSurface';
import { DisplayOutcomeShell } from './display-panel/DisplayOutcomeShell';
import { DisplayPreviewSurface } from './display-panel/DisplayPreviewSurface';
import { useDisplayRenderQueue } from './display-panel/useDisplayRenderQueue';
import { useLanguage } from '../../lib/language/language-context';
import { useRef } from 'react';

type DisplayPanelProps = Record<string, any>;

function DisplayPanel({
  activeExpressionLatex,
  activeFieldRef,
  activeLauncherCategory,
  activeResultCopyText,
  activeResultEditorLatex,
  calculusMainEditorActive,
  calculusMainEditorLatex = '',
  calculusMainEditorVariable,
  calculusKeyboardLayouts,
  calculusMenuFooterText,
  calculusRouteMeta,
  calculusScreen,
  clipboardNotice,
  copyActiveResult,
  copyText,
  copyableGuideExampleLatex,
  currentMode,
  deferredDisplayLatex,
  derivativePointValueRef,
  derivativePointWorkbench,
  derivativeWorkbench,
  displayHeaderLabel,
  displayMathLatex,
  displayOutcome,
  displayResultBadges,
  editorAnalysisStatusLabel,
  editorAnalysisStopped = false,
  editorRuntimeStopDisabled,
  editActiveExpression,
  formulaViewerSourceContext,
  getPeriodicStopReasonText,
  guideArticle,
  guideModeRef,
  guideRoute,
  guideRouteMeta,
  guideSearchInputRef,
  guideSearchQuery,
  hydrated,
  isCalculusMenuOpen,
  implicitDerivativeState,
  isLauncherOpen,
  launchGuideExample,
  launcherState,
  loadLatexIntoEditor,
  mainFieldRef,
  onRestartEditorAnalysis,
  onRunEditor,
  onOpenFormulaViewer,
  onStopEditorAnalysis,
  openPromptTarget,
  pasteIntoEditor,
  selectedCalculusMenuEntry,
  selectedGuideExample,
  selectedGuideListEntry,
  selectedLauncherApp,
  selectedLauncherCategory,
  setCalculusMainEditorLatex,
  setDerivativePointWorkbench,
  setDerivativeWorkbench,
  setGuideQuery,
  setImplicitDerivativeState,
  settings,
  showEditorRuntimeControls = false,
  partialDerivativeState,
  setPartialDerivativeState,
  symbolicDisplayPrefs,
  triggerDisplayOutcomeAction,
  variableMemory,
}: DisplayPanelProps) {
  const panelRef = useRef<HTMLElement | null>(null);
  const { strings } = useLanguage();
  const runtimeText = strings.shell.runtimeControls;
  const commonStatusText = strings.common.status;
  const showApproxReadback = Boolean(
    displayOutcome
    && (displayOutcome.kind === 'success' || displayOutcome.kind === 'error')
    && settings.outputStyle !== 'exact'
    && displayOutcome.canonicalResult.approximations?.primary,
  );
  const {
    hasDisplayRenderQueue,
    scheduledDisplayBlocks,
    visibleDisplayBlockIds,
  } = useDisplayRenderQueue({
    displayOutcome,
    detailedFactsEnabled: Boolean(settings?.detailedFactsEnabled),
    getPeriodicStopReasonText,
    answerReadbackStyle: settings.outputStyle,
    showApproxReadback,
    sourceMode: currentMode,
  });
  const displayStatus = clipboardNotice ?? (
    hasDisplayRenderQueue
      ? commonStatusText.renderingResult
      : hydrated
          ? editorAnalysisStatusLabel ?? commonStatusText.ready
          : commonStatusText.loading
  );
  const stopDisabled = editorRuntimeStopDisabled ?? editorAnalysisStopped;
  const suppressCalculusExpressionPreview = calculusMainEditorActive;

  const panel = (
  <section
    ref={panelRef}
    className="display-panel"
  >
    <div className="display-header">
      <span className="display-header-label">{displayHeaderLabel}</span>
      {showEditorRuntimeControls ? (
        <div className="editor-runtime-controls" data-testid="editor-runtime-controls">
          <button
            type="button"
            data-testid="editor-runtime-run"
            onClick={onRunEditor}
            title={runtimeText.runTitle}
          >
            {runtimeText.run}
          </button>
          <button
            type="button"
            data-testid="editor-runtime-stop"
            onClick={onStopEditorAnalysis}
            disabled={stopDisabled}
            title={runtimeText.stopTitle}
          >
            {runtimeText.stop}
          </button>
          <button
            type="button"
            data-testid="editor-runtime-restart"
            onClick={onRestartEditorAnalysis}
            title={runtimeText.restartEditorTitle}
          >
            {runtimeText.restartEditor}
          </button>
        </div>
      ) : null}
      <span className="display-header-status" data-testid="display-status">{displayStatus}</span>
    </div>
    <DisplayEditorSurface
      activeFieldRef={activeFieldRef}
      activeLauncherCategory={activeLauncherCategory}
      calculusMainEditorActive={calculusMainEditorActive}
      calculusMainEditorLatex={calculusMainEditorLatex}
      calculusMainEditorVariable={calculusMainEditorVariable}
      calculusKeyboardLayouts={calculusKeyboardLayouts}
      calculusRouteMeta={calculusRouteMeta}
      calculusScreen={calculusScreen}
      currentMode={currentMode}
      deferredDisplayLatex={deferredDisplayLatex}
      derivativePointValueRef={derivativePointValueRef}
      derivativePointWorkbench={derivativePointWorkbench}
      derivativeWorkbench={derivativeWorkbench}
      implicitDerivativeState={implicitDerivativeState}
      displayMathLatex={displayMathLatex}
      guideArticle={guideArticle}
      guideModeRef={guideModeRef}
      guideRoute={guideRoute}
      guideRouteMeta={guideRouteMeta}
      isCalculusMenuOpen={isCalculusMenuOpen}
      isLauncherOpen={isLauncherOpen}
      launcherState={launcherState}
      mainFieldRef={mainFieldRef}
      onRunEditor={onRunEditor}
      selectedCalculusMenuEntry={selectedCalculusMenuEntry}
      selectedGuideListEntry={selectedGuideListEntry}
      selectedLauncherApp={selectedLauncherApp}
      selectedLauncherCategory={selectedLauncherCategory}
      setCalculusMainEditorLatex={setCalculusMainEditorLatex}
      setDerivativePointWorkbench={setDerivativePointWorkbench}
      setDerivativeWorkbench={setDerivativeWorkbench}
      setImplicitDerivativeState={setImplicitDerivativeState}
      settings={settings}
      partialDerivativeState={partialDerivativeState}
      setPartialDerivativeState={setPartialDerivativeState}
      variableMemory={variableMemory}
    />
    <DisplayPreviewSurface
      activeExpressionLatex={activeExpressionLatex}
      calculusRouteMeta={calculusRouteMeta}
      copyText={copyText}
      currentMode={currentMode}
      deferredDisplayLatex={deferredDisplayLatex}
      editActiveExpression={editActiveExpression}
      guideModeRef={guideModeRef}
      guideRoute={guideRoute}
      guideRouteMeta={guideRouteMeta}
      guideSearchInputRef={guideSearchInputRef}
      guideSearchQuery={guideSearchQuery}
      isCalculusMenuOpen={isCalculusMenuOpen}
      isLauncherOpen={isLauncherOpen}
      launcherState={launcherState}
      pasteIntoEditor={pasteIntoEditor}
      selectedCalculusMenuEntry={selectedCalculusMenuEntry}
      selectedGuideExample={selectedGuideExample}
      selectedGuideListEntry={selectedGuideListEntry}
      selectedLauncherApp={selectedLauncherApp}
      selectedLauncherCategory={selectedLauncherCategory}
      setGuideQuery={setGuideQuery}
      suppressExpressionPreview={suppressCalculusExpressionPreview}
    />
    <DisplayOutcomeShell
      activeExpressionLatex={activeExpressionLatex}
      activeLauncherCategory={activeLauncherCategory}
      activeResultCopyText={activeResultCopyText}
      activeResultEditorLatex={activeResultEditorLatex}
      calculusMenuFooterText={calculusMenuFooterText}
      calculusRouteMeta={calculusRouteMeta}
      calculusScreen={calculusScreen}
      copyActiveResult={copyActiveResult}
      copyText={copyText}
      copyableGuideExampleLatex={copyableGuideExampleLatex}
      currentMode={currentMode}
      displayOutcome={displayOutcome}
      displayResultBadges={displayResultBadges}
      formulaViewerSourceContext={formulaViewerSourceContext}
      guideModeRef={guideModeRef}
      guideRoute={guideRoute}
      guideRouteMeta={guideRouteMeta}
      isCalculusMenuOpen={isCalculusMenuOpen}
      isLauncherOpen={isLauncherOpen}
      launchGuideExample={launchGuideExample}
      launcherState={launcherState}
      loadLatexIntoEditor={loadLatexIntoEditor}
      openPromptTarget={openPromptTarget}
      onOpenFormulaViewer={onOpenFormulaViewer}
      scheduledDisplayBlocks={scheduledDisplayBlocks}
      selectedGuideExample={selectedGuideExample}
      symbolicDisplayPrefs={symbolicDisplayPrefs}
      triggerDisplayOutcomeAction={triggerDisplayOutcomeAction}
      visibleDisplayBlockIds={visibleDisplayBlockIds}
    />
  </section>
  );
  return panel;
}

export { DisplayPanel };
