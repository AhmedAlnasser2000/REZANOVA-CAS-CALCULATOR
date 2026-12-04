/* eslint-disable @typescript-eslint/no-explicit-any */
import { MathStatic } from '../../../components/MathStatic';

type DisplayPreviewSurfaceProps = Record<string, any>;

export function DisplayPreviewSurface({
  activeExpressionLatex,
  calculusRouteMeta,
  copyText,
  currentMode,
  deferredDisplayLatex,
  editActiveExpression,
  guideModeRef,
  guideRoute,
  guideRouteMeta,
  guideSearchInputRef,
  guideSearchQuery,
  isCalculusMenuOpen,
  isLauncherOpen,
  launcherState,
  pasteIntoEditor,
  selectedCalculusMenuEntry,
  selectedGuideExample,
  selectedGuideListEntry,
  selectedLauncherApp,
  selectedLauncherCategory,
  setGuideQuery,
  suppressExpressionPreview = false,
}: DisplayPreviewSurfaceProps) {
  const hasExpressionPreview =
    !suppressExpressionPreview
    && typeof deferredDisplayLatex === 'string'
    && deferredDisplayLatex.trim().length > 0;

  return (
    <div className="display-preview">
      {isLauncherOpen ? (
        <div className="launcher-preview-copy">
          {launcherState.level === 'root'
            ? selectedLauncherCategory?.description ?? ''
            : selectedLauncherApp?.description ?? ''}
        </div>
      ) : isCalculusMenuOpen ? (
        <div className="equation-preview-copy">
          <strong>{calculusRouteMeta?.label ?? selectedCalculusMenuEntry?.label ?? ''}</strong>
          <span>{selectedCalculusMenuEntry?.description ?? calculusRouteMeta?.description ?? ''}</span>
          <small>{calculusRouteMeta?.helpText}</small>
        </div>
      ) : currentMode === 'guide' && guideRouteMeta ? (
        <div className="guide-preview-copy">
          {(guideRoute.screen === 'search' || guideRoute.screen === 'symbolLookup') ? (
            <label className="guide-search-row">
              <span>Search</span>
              <input
                ref={guideSearchInputRef}
                className="guide-search-input"
                value={guideSearchQuery}
                onChange={(event) => setGuideQuery(event.target.value)}
                placeholder={guideRoute.screen === 'symbolLookup' ? 'sum, sigma, integral...' : 'Search topics, symbols, modes...'}
              />
            </label>
          ) : null}
          {guideRoute.screen === 'article' ? (
            <>
              <strong>{selectedGuideExample?.title ?? 'Worked examples'}</strong>
              <span>{selectedGuideExample?.explanation ?? 'Read the article and use Open in Tool to load an example.'}</span>
            </>
          ) : guideRoute.screen === 'modeGuide' && guideModeRef ? (
            <>
              <strong>{guideModeRef.title}</strong>
              <span>{guideModeRef.summary}</span>
            </>
          ) : (
            <>
              <strong>{selectedGuideListEntry?.title ?? guideRouteMeta.title}</strong>
              <span>{selectedGuideListEntry?.description ?? guideRouteMeta.description}</span>
            </>
          )}
        </div>
      ) : hasExpressionPreview ? (
        <div className="display-card-content" data-testid="display-expression-preview-card">
          <div className="display-card-actions">
            <button onClick={() => void copyText(
              activeExpressionLatex(),
              'Expression copied',
              'workspace-expression',
            )}>
              Copy Expr
            </button>
            <button onClick={editActiveExpression}>
              Edit Expr
            </button>
            <button onClick={() => void pasteIntoEditor()}>
              Paste
            </button>
          </div>
          <MathStatic
            className="preview-math"
            latex={deferredDisplayLatex}
            emptyLabel="Textbook preview"
            deferRender
          />
        </div>
      ) : null}
    </div>
  );
}
