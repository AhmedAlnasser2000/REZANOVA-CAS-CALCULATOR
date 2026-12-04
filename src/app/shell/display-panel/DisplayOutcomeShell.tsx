/* eslint-disable @typescript-eslint/no-explicit-any */
import { useCallback } from 'react';
import { MathStatic } from '../../../components/MathStatic';
import { NotationText } from '../../../components/NotationText';
import type {
  FormulaViewerArtifact,
  FormulaViewerSourceContext,
} from '../../runtime/formula-viewer-contract';
import { isCalculusMode } from '../../../lib/calculus/calculus-identity';
import type { DisplayBlock } from '../../../lib/display/result/display-blocks';
import { displaySolveSummaryPartsFromOutcome } from '../../../lib/display/result/display-read-model';
import { solveSummaryDetailLines } from '../../../lib/display/result-detail-lines';
import { resolveCanonicalResultForConsumer } from '../../../lib/result-contract/consumer';
import { DetailLineContent } from './DetailLineContent';
import { ResultSummaryBlock, ScheduledOutcomeBlocks } from './DisplayResultBlocks';

type DisplayOutcomeShellProps = Record<string, any>;

const MATH_TITLE_OPERATION_PATTERN =
  /(?:^|[\s([{,])(?:basis|change|col|coords|cross|det|diag|eigen|gram|invertible|ls|lu|mpow|null|orthogonal|plu|proj|qr|rank|rref|triple|unit)\s*(?:_[A-Za-z])?\s*\(/iu;

function shouldRenderTitleAsMath(title: string) {
  return /\\[A-Za-z]+|[{}^_]/u.test(title)
    || MATH_TITLE_OPERATION_PATTERN.test(title)
    || /^[A-Za-z]\s*[-+*/=×·]/u.test(title);
}

export function DisplayOutcomeShell({
  activeExpressionLatex,
  activeLauncherCategory,
  activeResultCopyText,
  activeResultEditorLatex,
  calculusMenuFooterText,
  calculusRouteMeta,
  calculusScreen,
  copyActiveResult,
  copyText,
  copyableGuideExampleLatex,
  currentMode,
  displayOutcome,
  displayResultBadges,
  formulaViewerSourceContext,
  guideModeRef,
  guideRoute,
  guideRouteMeta,
  isCalculusMenuOpen,
  isLauncherOpen,
  launchGuideExample,
  launcherState,
  loadLatexIntoEditor,
  openPromptTarget,
  onOpenFormulaViewer,
  scheduledDisplayBlocks,
  selectedGuideExample,
  symbolicDisplayPrefs,
  triggerDisplayOutcomeAction,
  visibleDisplayBlockIds,
}: DisplayOutcomeShellProps) {
  const displayResolution = displayOutcome?.kind === 'success' || displayOutcome?.kind === 'error'
    ? resolveCanonicalResultForConsumer(displayOutcome)
    : undefined;
  const displayPresentation = displayResolution?.ok ? displayResolution.presentation : undefined;
  const displayMetadata = displayResolution?.ok ? displayResolution.semantics.metadata : undefined;
  const resolvedInputLatex = displayPresentation?.requestLatex ?? '';
  const solveSummaryParts = displaySolveSummaryPartsFromOutcome(displayOutcome);
  const canOpenFormulaViewer = typeof onOpenFormulaViewer === 'function';
  const suppressResolvedInputReadback =
    isCalculusMode(currentMode)
    && (
      calculusScreen === 'derivative'
      || calculusScreen === 'derivativePoint'
      || calculusScreen === 'partialDerivative'
      || calculusScreen === 'implicitDerivative'
    );
  const resultTitle = isLauncherOpen
    ? launcherState.level === 'root'
      ? 'Menu'
      : `Menu > ${activeLauncherCategory?.label ?? ''}`
    : currentMode === 'guide' && guideRouteMeta
      ? guideRouteMeta.title
    : isCalculusMode(currentMode) && calculusRouteMeta
      ? displayPresentation?.title ?? calculusRouteMeta.label
    : displayPresentation?.title ?? displayOutcome?.title ?? 'Result';
  const titleText = typeof resultTitle === 'string' ? resultTitle : String(resultTitle);
  const renderTitleAsMath = shouldRenderTitleAsMath(titleText);
  const activeExpressionLatexText =
    typeof activeExpressionLatex === 'function' ? activeExpressionLatex() : '';
  const showResultTitle = true;
  const showResultTitleRow = showResultTitle || displayResultBadges.length > 0;
  const openFormulaViewerFromBlock = useCallback(async (block: DisplayBlock) => {
    if (typeof onOpenFormulaViewer !== 'function') {
      return;
    }
    const sourceContext: FormulaViewerSourceContext = {
      ...(formulaViewerSourceContext ?? {}),
      copyLatex: activeResultCopyText(),
      resolvedInputLatex,
      resultTitle: displayPresentation?.title ?? 'Result',
      sourceExpressionLatex: activeExpressionLatexText,
    };
    const { buildFormulaViewerArtifact } = await import('../../runtime/formula-viewer-artifacts');
    const artifact: FormulaViewerArtifact = buildFormulaViewerArtifact({
      block,
      displayBlocks: scheduledDisplayBlocks,
      source: sourceContext,
    });
    onOpenFormulaViewer(artifact);
  }, [
    activeExpressionLatexText,
    activeResultCopyText,
    displayPresentation?.title,
    formulaViewerSourceContext,
    onOpenFormulaViewer,
    resolvedInputLatex,
    scheduledDisplayBlocks,
  ]);

  return (
    <div className="display-result" data-testid="display-outcome-root">
      {showResultTitleRow ? (
        <div className="result-title-row">
          {showResultTitle ? (
            <div
              className={`result-title${renderTitleAsMath ? ' result-title--math' : ''}`}
              data-testid="display-outcome-title"
            >
              {renderTitleAsMath ? (
                <MathStatic
                  block={false}
                  className="result-title-math"
                  latex={titleText}
                  normalizeDisplay={false}
                />
              ) : titleText}
            </div>
          ) : null}
          {displayResultBadges.length > 0 ? (
            <div className="result-badges">
              {displayResultBadges.map((badge: any) => (
                <span key={badge.label} className={badge.className}>
                  {badge.label}
                </span>
              ))}
            </div>
          ) : null}
        </div>
      ) : null}
      {isLauncherOpen ? (
        <div className="result-approx">
          {launcherState.level === 'root'
            ? 'Use EXE/F1 or keys 1-5 to open a category.'
            : 'Use EXE/F1 or the shown digit hotkeys to open an app.'}
        </div>
      ) : currentMode === 'guide' && guideRouteMeta ? (
        <>
          {guideRoute.screen === 'article' && selectedGuideExample ? (
            <>
              <div className="result-approx">{selectedGuideExample.expected}</div>
              <div className="display-card-actions">
                <button onClick={() => launchGuideExample(selectedGuideExample)}>
                  Open in Tool
                </button>
                <button onClick={() => void copyText(
                  copyableGuideExampleLatex(selectedGuideExample),
                  'Example copied',
                  'guide',
                )}>
                  Copy Expr
                </button>
              </div>
            </>
          ) : guideRoute.screen === 'modeGuide' && guideModeRef ? (
            <div className="warning-stack">
              {guideModeRef.bestFor.map((item: any) => (
                <div key={item} className="result-approx">{item}</div>
              ))}
            </div>
          ) : (
            <div className="result-approx">{guideRouteMeta.description}</div>
          )}
        </>
      ) : isCalculusMenuOpen ? (
        <div className="result-approx">{calculusMenuFooterText}</div>
      ) : null}
      {isCalculusMode(currentMode) && !isCalculusMenuOpen && !displayOutcome ? (
        <div className="result-approx">{calculusRouteMeta?.helpText}</div>
      ) : null}
      {!isLauncherOpen
      && !isCalculusMenuOpen
      && currentMode !== 'guide' && currentMode !== 'labs'
      && (displayOutcome?.kind === 'success' || displayOutcome?.kind === 'error')
      && !suppressResolvedInputReadback
      && resolvedInputLatex
      && resolvedInputLatex.trim() !== activeExpressionLatexText.trim() ? (
        <>
          <div className="result-approx">Resolved form</div>
          <MathStatic
            className="preview-math resolved-preview-math"
            latex={resolvedInputLatex}
          />
        </>
      ) : null}
      {!isLauncherOpen
      && !isCalculusMenuOpen
      && currentMode !== 'guide' && currentMode !== 'labs'
      && (displayOutcome?.kind === 'success' || displayOutcome?.kind === 'error')
      && displayPresentation?.summaries?.transform?.text ? (
          <div className="result-summary-block">
            <div className="result-summary-label">Transform</div>
            <NotationText
              className="result-approx result-summary-text"
              text={displayPresentation.summaries.transform.text}
            />
            {displayPresentation.summaries.transform.mathLatex ? (
              <MathStatic
                className="preview-math result-summary-math"
                displayPrefs={symbolicDisplayPrefs}
                latex={displayPresentation.summaries.transform.mathLatex}
                block={false}
              />
            ) : null}
          </div>
      ) : null}
      {!isLauncherOpen
      && !isCalculusMenuOpen
      && currentMode !== 'guide' && currentMode !== 'labs'
      && (displayOutcome?.kind === 'success' || displayOutcome?.kind === 'error')
      && solveSummaryParts?.length ? (
        <ResultSummaryBlock
          collapsible
          defaultCollapsed
          label="Solve Note"
          testId="display-outcome-solve-summary"
        >
          {solveSummaryDetailLines(solveSummaryParts).map(({ line, parts }, index: number) => (
            <div
              key={`${line}-${index}`}
              className="result-approx result-summary-text result-detail-line"
            >
              <DetailLineContent
                line={line}
                parts={parts}
                symbolicDisplayPrefs={symbolicDisplayPrefs}
              />
            </div>
          ))}
        </ResultSummaryBlock>
      ) : null}
      {!isLauncherOpen
      && !isCalculusMenuOpen
      && currentMode !== 'guide' && currentMode !== 'labs'
      && (displayOutcome?.kind === 'success' || displayOutcome?.kind === 'error')
      && displayMetadata?.numericMethod ? (
        <NotationText
          className="result-approx"
          text={`Numeric method: ${displayMetadata.numericMethod}`}
        />
      ) : null}
      {!isLauncherOpen && !isCalculusMenuOpen && currentMode !== 'guide' && currentMode !== 'labs' && (displayOutcome?.kind === 'success' || displayOutcome?.kind === 'error') ? (
        <div className="display-card-actions" data-testid="display-outcome-actions">
          <button
            data-testid="display-outcome-action-copy-result"
            onClick={() => void (
              typeof copyActiveResult === 'function'
                ? copyActiveResult()
                : copyText(activeResultCopyText(), 'Result copied', 'display')
            )}
          >
            Copy Result
          </button>
          {displayOutcome.actions && displayOutcome.actions.length > 0
            ? displayOutcome.actions.map((action: any) => (
              <button
                key={`${action.kind}-${'target' in action ? action.target : action.mode}-${action.math.canonicalLatex}`}
                data-testid={
                  action.kind === 'send'
                    ? `display-outcome-action-send-${action.target}`
                    : `display-outcome-action-load-${action.mode}`
                }
                onClick={() => triggerDisplayOutcomeAction(action)}
              >
                {action.kind === 'send'
                  ? action.target === 'equation'
                    ? 'Open in Equation'
                    : 'Send to Calc'
                  : action.mode === 'geometry'
                    ? 'Use in Geometry'
                    : action.mode === 'statistics'
                      ? 'Use in Statistics'
                      : 'Use in Trigonometry'}
              </button>
            ))
            : activeResultEditorLatex()
              ? (
                <button
                  data-testid="display-outcome-action-to-editor"
                  onClick={() => loadLatexIntoEditor(activeResultEditorLatex())}
                >
                  To Editor
                </button>
              )
              : null}
        </div>
      ) : null}
      {!isLauncherOpen && !isCalculusMenuOpen && currentMode !== 'guide' && currentMode !== 'labs' && displayOutcome?.kind === 'success' ? (
        <div data-testid="display-outcome-success">
          <ScheduledOutcomeBlocks
            onOpenFormulaViewer={canOpenFormulaViewer ? openFormulaViewerFromBlock : undefined}
            scheduledDisplayBlocks={scheduledDisplayBlocks}
            symbolicDisplayPrefs={symbolicDisplayPrefs}
            visibleDisplayBlockIds={visibleDisplayBlockIds}
          />
        </div>
      ) : null}
      {!isLauncherOpen && !isCalculusMenuOpen && currentMode !== 'guide' && currentMode !== 'labs' && displayOutcome?.kind === 'prompt' ? (
        <div className="result-prompt">
          <div className="result-prompt-message">{displayOutcome.message}</div>
          <button className="prompt-action" onClick={openPromptTarget}>Open Equation</button>
        </div>
      ) : null}
      {!isLauncherOpen && !isCalculusMenuOpen && currentMode !== 'guide' && currentMode !== 'labs' && displayOutcome?.kind === 'error' ? (
        <div data-testid="display-outcome-error">
          <ScheduledOutcomeBlocks
            onOpenFormulaViewer={canOpenFormulaViewer ? openFormulaViewerFromBlock : undefined}
            scheduledDisplayBlocks={scheduledDisplayBlocks}
            symbolicDisplayPrefs={symbolicDisplayPrefs}
            visibleDisplayBlockIds={visibleDisplayBlockIds}
          />
        </div>
      ) : null}
    </div>
  );
}
