import { useMemo } from 'react';
import type { MathfieldElement } from 'mathlive';
import type { useCalculateRuntime } from '../useCalculateRuntime';
import type { CalculateSurfaceState } from '../workspace-surface-state';
import {
  DEFAULT_INTEGRAL_WORKBENCH,
  DEFAULT_LIMIT_WORKBENCH,
} from '../../../lib/calculus/calculus-workbench-defaults';
import { dormantNoop, dormantRef } from './dormant-shared';

type CalculateRuntime = ReturnType<typeof useCalculateRuntime>;
type CalculateRuntimeOptions = Parameters<typeof useCalculateRuntime>[0];

/** The locked Calculate workspace's stand-in (W0-PREP): the real hook's shape, its starting values, no actions. */
export function useDormantCalculateRuntime(options: CalculateRuntimeOptions): CalculateRuntime {
  const {
    derivativeFieldRef,
    derivativePointFieldRef,
    derivativePointValueRef,
    derivativePointWorkbench,
    derivativeWorkbench,
    setDerivativePointWorkbench,
    setDerivativeWorkbench,
  } = options;
  const refs = useMemo(() => ({
    calculateMenuPanelRef: dormantRef<HTMLDivElement>(),
    integralFieldRef: dormantRef<MathfieldElement>(),
    integralLowerRef: dormantRef<HTMLInputElement>(),
    limitFieldRef: dormantRef<MathfieldElement>(),
    limitTargetRef: dormantRef<HTMLInputElement>(),
  }), []);
  const initialSurface = useMemo<CalculateSurfaceState>(() => ({
    calculateLatex: '',
    calculateScreen: 'standard',
    calculateAlgebraTrayOpen: false,
    calculateMenuSelection: 0,
    calculateReplayVariableSubstitutions: null,
    derivativeWorkbench,
    derivativePointWorkbench,
    integralWorkbench: DEFAULT_INTEGRAL_WORKBENCH,
    limitWorkbench: DEFAULT_LIMIT_WORKBENCH,
  }), [derivativePointWorkbench, derivativeWorkbench]);

  return {
    ...refs,
    applyCalculateSeed: dormantNoop,
    calculateAlgebraTrayOpen: initialSurface.calculateAlgebraTrayOpen,
    calculateLatex: initialSurface.calculateLatex,
    calculateMenuEntries: [],
    calculateMenuFooterText: '',
    calculateMenuSelection: initialSurface.calculateMenuSelection,
    calculateReplayVariableSubstitutions: initialSurface.calculateReplayVariableSubstitutions,
    calculateRouteMeta: null,
    calculateScreen: initialSurface.calculateScreen,
    calculateWorkbenchExpression: { latex: '' },
    captureCalculateSurfaceState: () => initialSurface,
    clearCalculateReplayVariableSubstitutions: dormantNoop,
    currentCalculateHistoryContext: () => ({}),
    cycleLimitDirection: dormantNoop,
    derivativeFieldRef,
    derivativePointFieldRef,
    derivativePointValueRef,
    derivativePointWorkbench,
    derivativeWorkbench,
    integralWorkbench: initialSurface.integralWorkbench,
    isCalculateMenuOpen: false,
    isCalculateToolOpen: false,
    limitWorkbench: initialSurface.limitWorkbench,
    moveCurrentCalculateMenuSelection: dormantNoop,
    openCalculateMenuDigitEntry: dormantNoop,
    openCalculateMenuEntry: dormantNoop,
    openCalculateScreen: dormantNoop,
    openSelectedCalculateMenuEntry: dormantNoop,
    resetCalculateRuntime: dormantNoop,
    resetCurrentCalculateScreen: dormantNoop,
    restoreCalculateHistoryEntry: dormantNoop,
    restoreCalculateSurfaceState: dormantNoop,
    runCalculateAction: dormantNoop,
    runCalculateAlgebraTransformAction: dormantNoop,
    runCalculateWorkbenchAction: dormantNoop,
    selectedCalculateMenuEntry: undefined,
    setCalculateAlgebraTrayOpen: dormantNoop,
    setCalculateLatex: dormantNoop,
    setCalculateMenuSelection: dormantNoop,
    setCalculateScreen: dormantNoop,
    setDerivativePointWorkbench,
    setDerivativeWorkbench,
    setIntegralWorkbench: dormantNoop,
    setLimitWorkbench: dormantNoop,
    toggleCalculateAlgebraTray: dormantNoop,
    toggleIntegralKind: dormantNoop,
  };
}
