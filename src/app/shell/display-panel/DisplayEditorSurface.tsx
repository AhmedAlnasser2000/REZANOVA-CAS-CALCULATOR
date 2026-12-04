/* eslint-disable @typescript-eslint/no-explicit-any */
import { lazy, Suspense } from 'react';
import { MathEditor } from '../../../components/MathEditor';
import { MathStatic } from '../../../components/MathStatic';
import { SignedNumberDraftInput } from '../../../components/SignedNumberDraftInput';
import { VariableHintStrip } from '../../../components/VariableHintStrip';
import { isCalculusMode } from '../../../lib/calculus/calculus-identity';
import {
  derivativeVariableLatex,
  parseDerivativeVariable,
} from '../../../lib/calculus/derivative-target';
import {
  formatDerivativeAppliedPath,
  formatDerivativeOperator,
  type DerivativeOperatorKind,
} from '../../../lib/calculus/derivative-operator';
import { parseNaturalDerivativeRequest } from '../../../lib/calculus/derivative-request';
import {
  parseNaturalLimitRequest,
  type NaturalLimitTarget,
} from '../../../lib/calculus/limit-request';

type DisplayEditorSurfaceProps = Record<string, any>;

const CalculusLimitEditorHost = lazy(async () => {
  const module = await import('./CalculusLimitPiecewiseSurface');
  return { default: module.CalculusLimitEditorHost };
});

const CalculusLimitReadbackBody = lazy(async () => {
  const module = await import('./CalculusLimitPiecewiseSurface');
  return { default: module.CalculusLimitReadbackBody };
});

function limitTargetReadbackLatex(target: NaturalLimitTarget) {
  if (target.kind === 'infinite') {
    return target.normalizedTargetLatex;
  }
  if (target.direction === 'left') {
    return `${target.normalizedTargetLatex}^{-}`;
  }
  if (target.direction === 'right') {
    return `${target.normalizedTargetLatex}^{+}`;
  }
  return target.normalizedTargetLatex;
}

export function DisplayEditorSurface({
  activeFieldRef,
  activeLauncherCategory,
  calculusMainEditorActive,
  calculusMainEditorLatex,
  calculusMainEditorVariable,
  calculusKeyboardLayouts,
  calculusRouteMeta,
  calculusScreen,
  currentMode,
  deferredDisplayLatex,
  derivativePointValueRef,
  derivativePointWorkbench,
  displayMathLatex,
  guideArticle,
  guideModeRef,
  guideRoute,
  guideRouteMeta,
  implicitDerivativeState,
  isCalculusMenuOpen,
  isLauncherOpen,
  launcherState,
  mainFieldRef,
  onRunEditor,
  selectedCalculusMenuEntry,
  selectedGuideListEntry,
  selectedLauncherApp,
  selectedLauncherCategory,
  setCalculusMainEditorLatex,
  setDerivativePointWorkbench,
  setImplicitDerivativeState,
  settings,
  variableMemory,
}: DisplayEditorSurfaceProps) {
  const calculusMainEditorTarget = calculusMainEditorVariable ?? (calculusScreen === 'laplace' ? 't' : 'x');
  const calculusMainEditorTargetLatex = derivativeVariableLatex(calculusMainEditorTarget);
  const implicitIndependentVariable = implicitDerivativeState?.independentVariable ?? 'x';
  const implicitDependentVariable = implicitDerivativeState?.dependentVariable ?? 'y';
  const implicitIndependentParsed = parseDerivativeVariable(implicitIndependentVariable);
  const implicitDependentParsed = parseDerivativeVariable(implicitDependentVariable);
  const implicitIndependentLatex = derivativeVariableLatex(implicitIndependentVariable);
  const implicitDependentLatex = derivativeVariableLatex(implicitDependentVariable);
  const implicitVariablesMatch =
    implicitIndependentParsed.ok
    && implicitDependentParsed.ok
    && implicitIndependentParsed.variable === implicitDependentParsed.variable;
  const implicitDerivativeDisplay = `d${implicitDependentLatex}/d${implicitIndependentLatex}`;
  const calculusMainEditorContextLabel = calculusScreen === 'partialDerivative'
    ? `partial/partial ${calculusMainEditorTargetLatex}`
    : calculusScreen === 'implicitDerivative'
      ? implicitDerivativeDisplay
    : calculusScreen === 'derivative' || calculusScreen === 'derivativePoint'
      ? `d/d${calculusMainEditorTargetLatex}`
      : null;
  const calculusMainEditorFunctionHint =
    calculusScreen === 'implicitDerivative'
      ? `F(${implicitIndependentLatex}, ${implicitDependentLatex})=0`
      : calculusScreen === 'partialDerivative'
      ? `f(${calculusMainEditorTargetLatex}, ...)`
      : `f(${calculusMainEditorTargetLatex})`;
  // Words go in \text{}; the rest is real math (see the Math Editor Placeholder Policy).
  const calculusMainEditorPlaceholderLatex =
    calculusScreen === 'laplace'
      ? String.raw`\text{Enter }f(t)`
      : calculusScreen === 'limit'
        ? String.raw`\text{Enter a limit expression}`
      : calculusScreen === 'implicitDerivative'
        ? String.raw`\text{Enter a relation in }${implicitIndependentLatex}\text{ and }${implicitDependentLatex}`
      : calculusScreen === 'partialDerivative'
        ? String.raw`\text{Enter }\frac{\partial}{\partial z}\left(f(x,z)\right)`
      : calculusScreen === 'derivative' || calculusScreen === 'derivativePoint'
        ? String.raw`\text{Enter }\frac{d}{dz}\left(f(z)\right)`
      : calculusMainEditorContextLabel
        ? String.raw`\text{Enter }${calculusMainEditorFunctionHint}`
        : String.raw`\text{Enter an integrand in }x`;
  const calculusDerivativeRailActive = calculusScreen === 'derivative'
    || calculusScreen === 'derivativePoint'
    || calculusScreen === 'partialDerivative';
  const calculusLimitRailActive = calculusScreen === 'limit';
  const calculusImplicitRailActive = calculusScreen === 'implicitDerivative';
  const calculusRailKind: DerivativeOperatorKind =
    calculusScreen === 'partialDerivative' ? 'partial' : 'derivative';
  const calculusRailNaturalRequest = calculusDerivativeRailActive
    ? parseNaturalDerivativeRequest(calculusMainEditorLatex, calculusRailKind)
    : null;
  const calculusRailOperator = calculusDerivativeRailActive
    && calculusRailNaturalRequest?.ok
    ? { ok: true as const, operator: calculusRailNaturalRequest.request.operator }
    : null;
  const calculusRailResolvedVariable =
    calculusRailOperator?.ok
      ? calculusRailOperator.operator.writtenFactors[0]?.variable
      : undefined;
  const calculusRailVariableLatex = calculusRailResolvedVariable
    ? derivativeVariableLatex(calculusRailResolvedVariable)
    : '?';
  const calculusRailOperatorLabel = calculusRailOperator?.ok
    ? formatDerivativeOperator(calculusRailOperator.operator, settings?.mathNotationDisplay ?? 'rendered')
    : calculusRailKind === 'partial' ? '∂/∂?' : 'd/d?';
  const calculusRailAppliedPath = calculusRailOperator?.ok
    ? formatDerivativeAppliedPath(calculusRailOperator.operator)
    : '';
  const calculusRailBodyLatex = calculusRailNaturalRequest?.ok
    ? calculusRailNaturalRequest.request.bodyLatex
    : '';
  const calculusRailFunctionHint = calculusScreen === 'partialDerivative'
    ? `f(${calculusRailVariableLatex}, ...)`
    : `f(${calculusRailVariableLatex})`;
  const calculusRailReadbackTestId = calculusScreen === 'partialDerivative'
    ? 'calculus-partial-derivative-readback'
    : calculusScreen === 'derivativePoint'
      ? 'calculus-derivative-point-readback'
      : 'calculus-derivative-readback';
  const calculusLimitRailRequest = calculusLimitRailActive
    ? parseNaturalLimitRequest(calculusMainEditorLatex)
    : null;
  const calculusLimitRailParsed = calculusLimitRailRequest?.ok ? calculusLimitRailRequest.request : null;
  const calculusLimitRailTarget = calculusLimitRailParsed
    ? limitTargetReadbackLatex(calculusLimitRailParsed.target)
    : '';
  const calculusLimitRailWritten = calculusLimitRailParsed
    ? `\\lim_{${calculusLimitRailParsed.variableLatex}\\to ${calculusLimitRailTarget}}`
    : '';
  const calculusLimitRailApproaches = calculusLimitRailParsed
    ? `${calculusLimitRailParsed.variableLatex}\\to ${calculusLimitRailTarget}`
    : '';
  const setImplicitVariable = (
    field: 'independentVariable' | 'dependentVariable',
    value: string,
  ) => {
    const parsed = parseDerivativeVariable(value);
    setImplicitDerivativeState?.((currentState: any) => ({
      ...currentState,
      [field]: parsed.ok ? parsed.variable : value.trim(),
    }));
  };

  return (
    <div className="display-editor">
      {!isLauncherOpen && isCalculusMode(currentMode) && calculusRouteMeta ? (
        <div className="equation-route">
          <div className="equation-breadcrumbs">
            {calculusRouteMeta.breadcrumb.map((segment: any) => (
              <span key={`calculus-${calculusScreen}-${segment}`} className="equation-breadcrumb">
                {segment}
              </span>
            ))}
          </div>
          <div className="equation-route-copy">
            <strong>{calculusRouteMeta.label}</strong>
            <span className="equation-badge">Calculus</span>
          </div>
        </div>
      ) : null}
      {!isLauncherOpen && currentMode === 'guide' && guideRouteMeta ? (
        <div className="guide-display">
          <div className="guide-breadcrumbs">
            {guideRouteMeta.breadcrumb.map((segment: any) => (
              <span key={`${guideRoute.screen}-${segment}`} className="guide-breadcrumb">
                {segment}
              </span>
            ))}
          </div>
          <div className="guide-display-copy">
            <strong>
              {guideRoute.screen === 'article'
                ? (guideArticle?.title ?? guideRouteMeta.title)
                : guideRoute.screen === 'modeGuide' && guideModeRef
                  ? guideModeRef.title
                  : (selectedGuideListEntry?.title ?? guideRouteMeta.title)}
            </strong>
          </div>
          <p className="guide-display-summary">
            {guideRoute.screen === 'article'
              ? (guideArticle?.summary ?? guideRouteMeta.description)
              : guideRoute.screen === 'modeGuide' && guideModeRef
                ? guideModeRef.summary
                : (selectedGuideListEntry?.description ?? guideRouteMeta.description)}
          </p>
        </div>
      ) : null}
      {isLauncherOpen ? (
        <div className="launcher-display">
          <span className="launcher-display-index">
            {launcherState.level === 'root'
              ? selectedLauncherCategory?.hotkey ?? ''
              : selectedLauncherApp?.hotkey ?? ''}
          </span>
          <div className="launcher-display-copy">
            <strong className="launcher-display-label">
              {launcherState.level === 'root'
                ? (selectedLauncherCategory?.label ?? 'Menu')
                : (selectedLauncherApp?.label ?? 'Menu')}
            </strong>
            <small className="launcher-display-breadcrumb">
              {launcherState.level === 'root'
                ? 'Menu'
                : `Menu > ${activeLauncherCategory?.label ?? ''}`}
            </small>
          </div>
        </div>
      ) : null}
      {isCalculusMenuOpen ? (
        <div className="launcher-display equation-display-choice">
          <span className="launcher-display-index">{selectedCalculusMenuEntry?.hotkey ?? ''}</span>
          <strong className="launcher-display-label">{selectedCalculusMenuEntry?.label ?? 'Calculus'}</strong>
        </div>
      ) : null}
      {!isLauncherOpen && calculusMainEditorActive ? (
        <div className="main-editor-stack">
          {calculusLimitRailActive ? (
            <Suspense
              fallback={(
                <MathEditor
                  ref={mainFieldRef}
                  dataTestId="main-editor"
                  className="main-mathfield"
                  value={calculusMainEditorLatex}
                  modeId="calculus"
                  screenHint={calculusScreen}
                  onSubmit={onRunEditor}
                  onChange={setCalculusMainEditorLatex}
                  keyboardLayouts={calculusKeyboardLayouts}
                  onFocus={(field) => {
                    activeFieldRef.current = field;
                  }}
                  placeholderLatex={calculusMainEditorPlaceholderLatex}
                />
              )}
            >
              <CalculusLimitEditorHost
                activeFieldRef={activeFieldRef}
                keyboardLayouts={calculusKeyboardLayouts}
                mainFieldRef={mainFieldRef}
                onChange={setCalculusMainEditorLatex}
                onSubmit={onRunEditor}
                placeholderLatex={calculusMainEditorPlaceholderLatex}
                requestLatex={calculusMainEditorLatex}
                screenHint={calculusScreen}
              />
            </Suspense>
          ) : (
            <MathEditor
              ref={mainFieldRef}
              dataTestId="main-editor"
              className="main-mathfield"
              value={calculusMainEditorLatex}
              modeId="calculus"
              screenHint={calculusScreen}
              onSubmit={onRunEditor}
              onChange={setCalculusMainEditorLatex}
              keyboardLayouts={calculusKeyboardLayouts}
              onFocus={(field) => {
                activeFieldRef.current = field;
              }}
              placeholderLatex={calculusMainEditorPlaceholderLatex}
            />
          )}
          {calculusDerivativeRailActive ? (
            <div className="calculus-operator-rail" data-testid="calculus-operator-rail">
              <span
                className="equation-badge calculus-operator-badge"
                data-testid="calculus-main-editor-context"
              >
                {calculusRailOperatorLabel}
              </span>
              <span className="variable-hint">{calculusRailFunctionHint}</span>
              <div className="calculus-operator-readback" data-testid={calculusRailReadbackTestId}>
                <span>
                  Written <strong>{calculusRailOperatorLabel}</strong>
                </span>
                {calculusRailAppliedPath ? (
                  <span>
                    Applied <strong>{calculusRailAppliedPath}</strong>
                  </span>
                ) : null}
                {calculusRailBodyLatex ? (
                  <span>
                    Body <strong>{calculusRailBodyLatex}</strong>
                  </span>
                ) : (
                  <span>Body needed</span>
                )}
              </div>
              {calculusScreen === 'derivativePoint' ? (
                <label className="range-field calculus-operator-rail__point">
                  <span>{calculusRailResolvedVariable
                    ? `Point ${calculusRailVariableLatex} =`
                    : 'Point value ='}</span>
                  <SignedNumberDraftInput
                    ref={derivativePointValueRef}
                    value={derivativePointWorkbench?.point ?? ''}
                    onValueChange={(point) =>
                      setDerivativePointWorkbench?.((currentState: any) => ({
                        ...currentState,
                        point,
                      }))
                    }
                  />
                </label>
              ) : null}
            </div>
          ) : calculusLimitRailActive ? (
            <div className="calculus-operator-rail" data-testid="calculus-limit-readback-rail">
              <span
                className="equation-badge calculus-operator-badge"
                data-testid="calculus-main-editor-context"
              >
                lim
              </span>
              <span className="variable-hint">full limit expression</span>
              <div className="calculus-limit-readback" data-testid="calculus-limit-readback">
                {calculusLimitRailParsed ? (
                  <>
                    <span className="calculus-limit-readback__cell">
                      <span className="calculus-limit-readback__label">Written</span>
                      <MathStatic
                        className="calculus-readback-math calculus-limit-readback__math"
                        latex={calculusLimitRailWritten}
                        deferRender
                      />
                    </span>
                    <span className="calculus-limit-readback__cell">
                      <span className="calculus-limit-readback__label">Approaches</span>
                      <MathStatic
                        className="calculus-readback-math calculus-limit-readback__math"
                        latex={calculusLimitRailApproaches}
                        deferRender
                      />
                    </span>
                    <span className="calculus-limit-readback__cell">
                      <span className="calculus-limit-readback__label">Body</span>
                      <Suspense
                        fallback={(
                          <MathStatic
                            className="calculus-readback-math calculus-limit-readback__math"
                            latex={calculusLimitRailParsed.bodyLatex}
                            deferRender
                          />
                        )}
                      >
                        <CalculusLimitReadbackBody bodyLatex={calculusLimitRailParsed.bodyLatex} />
                      </Suspense>
                    </span>
                  </>
                ) : (
                  <span className="calculus-limit-readback__empty">Limit expression needed</span>
                )}
              </div>
            </div>
          ) : calculusImplicitRailActive ? (
            <div className="calculus-operator-rail calculus-implicit-rail" data-testid="calculus-operator-rail">
              <span
                className="equation-badge calculus-operator-badge"
                data-testid="calculus-main-editor-context"
              >
                {implicitDerivativeDisplay}
              </span>
              <span className="variable-hint">{calculusMainEditorFunctionHint}</span>
              <div className="calculus-implicit-variable-control" data-testid="calculus-implicit-derivative-variables">
                <label className="range-field calculus-implicit-variable-field">
                  <span>Differentiate with respect to</span>
                  <input
                    data-testid="calculus-implicit-independent-input"
                    value={implicitIndependentVariable}
                    onChange={(event) => setImplicitVariable('independentVariable', event.target.value)}
                    spellCheck={false}
                  />
                </label>
                <label className="range-field calculus-implicit-variable-field">
                  <span>Dependent variable</span>
                  <input
                    data-testid="calculus-implicit-dependent-input"
                    value={implicitDependentVariable}
                    onChange={(event) => setImplicitVariable('dependentVariable', event.target.value)}
                    spellCheck={false}
                  />
                </label>
                {!implicitIndependentParsed.ok ? (
                  <p className="equation-hint calculus-target-error" data-testid="calculus-implicit-independent-error">
                    {implicitIndependentParsed.error}
                  </p>
                ) : null}
                {!implicitDependentParsed.ok ? (
                  <p className="equation-hint calculus-target-error" data-testid="calculus-implicit-dependent-error">
                    {implicitDependentParsed.error}
                  </p>
                ) : null}
                {implicitVariablesMatch ? (
                  <p className="equation-hint calculus-target-error" data-testid="calculus-implicit-variable-match-error">
                    Choose different variables.
                  </p>
                ) : null}
              </div>
            </div>
          ) : (
            <VariableHintStrip
              latex={calculusMainEditorLatex}
              mode="calculus"
              screenHint={calculusScreen}
              activeVariable={calculusMainEditorTarget}
              boundVariables={[calculusMainEditorTarget]}
              storedVariables={variableMemory}
            />
          )}
        </div>
      ) : null}
      {!isLauncherOpen && !isCalculusMenuOpen && !calculusMainEditorActive && isCalculusMode(currentMode) ? (
        <div className="display-standby">
          <MathStatic
            className="standby-math"
            latex={displayMathLatex ?? deferredDisplayLatex}
            emptyLabel="Structured results stay here."
            deferRender={!displayMathLatex}
          />
        </div>
      ) : null}
    </div>
  );
}
