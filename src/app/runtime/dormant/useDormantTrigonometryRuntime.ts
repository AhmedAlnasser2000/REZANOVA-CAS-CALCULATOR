import { useMemo } from 'react';
import type { MathfieldElement } from 'mathlive';
import type { TrigIdentityState } from '../../../types/calculator';
import type { useTrigonometryRuntime } from '../useTrigonometryRuntime';
import type { TrigonometrySurfaceState } from '../workspace-surface-state';
import { createCoreDraftState } from '../../../lib/modes/core-mode';
import {
  DEFAULT_ANGLE_CONVERT_STATE,
  DEFAULT_COSINE_RULE_STATE,
  DEFAULT_RIGHT_TRIANGLE_STATE,
  DEFAULT_SINE_RULE_STATE,
  DEFAULT_SPECIAL_ANGLES_EXPRESSION,
  DEFAULT_TRIG_EQUATION_STATE,
  DEFAULT_TRIG_FUNCTION_STATE,
  DEFAULT_TRIG_IDENTITY_STATE,
  DEFAULT_TRIG_PERIOD_PHASE_STATE,
  TRIG_TARGET_FORM_LABELS,
} from '../../../lib/trigonometry/defaults';
import { dormantNoop, dormantRef } from './dormant-shared';

type TrigonometryRuntime = ReturnType<typeof useTrigonometryRuntime>;
type TrigonometryRuntimeOptions = Parameters<typeof useTrigonometryRuntime>[0];

const INITIAL_SURFACE: TrigonometrySurfaceState = {
  trigScreen: 'home',
  trigMenuSelection: { home: 0, identitiesHome: 0, equationsHome: 0, trianglesHome: 0 },
  trigFunctionState: DEFAULT_TRIG_FUNCTION_STATE,
  trigIdentityState: DEFAULT_TRIG_IDENTITY_STATE,
  trigEquationState: DEFAULT_TRIG_EQUATION_STATE,
  rightTriangleState: DEFAULT_RIGHT_TRIANGLE_STATE,
  sineRuleState: DEFAULT_SINE_RULE_STATE,
  cosineRuleState: DEFAULT_COSINE_RULE_STATE,
  angleConvertState: DEFAULT_ANGLE_CONVERT_STATE,
  periodPhaseState: DEFAULT_TRIG_PERIOD_PHASE_STATE,
  specialAnglesExpression: DEFAULT_SPECIAL_ANGLES_EXPRESSION,
  trigDraftState: createCoreDraftState('', 'shorthand', 'guided', true),
};

const TARGET_FORM_LABELS = Object.entries(TRIG_TARGET_FORM_LABELS) as Array<[TrigIdentityState['targetForm'], string]>;

/** The locked Trigonometry workspace's stand-in (W0-PREP): the real hook's shape, its starting values, no actions. */
export function useDormantTrigonometryRuntime(options: TrigonometryRuntimeOptions): TrigonometryRuntime {
  const { angleUnit, openLauncher } = options;
  const refs = useMemo(() => ({
    angleConvertValueRef: dormantRef<HTMLInputElement>(),
    cosineRuleSideARef: dormantRef<HTMLInputElement>(),
    rightTriangleSideARef: dormantRef<HTMLInputElement>(),
    sineRuleSideARef: dormantRef<HTMLInputElement>(),
    trigDraftFieldRef: dormantRef<MathfieldElement>(),
    trigMenuPanelRef: dormantRef<HTMLDivElement>(),
  }), []);
  const trigStateSnapshot = useMemo<TrigonometryRuntime['trigStateSnapshot']>(() => ({
    trigFunction: INITIAL_SURFACE.trigFunctionState,
    trigIdentity: INITIAL_SURFACE.trigIdentityState,
    trigEquation: { ...INITIAL_SURFACE.trigEquationState, angleUnit },
    rightTriangle: INITIAL_SURFACE.rightTriangleState,
    sineRule: INITIAL_SURFACE.sineRuleState,
    cosineRule: INITIAL_SURFACE.cosineRuleState,
    angleConvert: INITIAL_SURFACE.angleConvertState,
    periodPhase: INITIAL_SURFACE.periodPhaseState,
    specialAnglesExpression: INITIAL_SURFACE.specialAnglesExpression,
  }), [angleUnit]);

  return {
    ...refs,
    angleConvertState: INITIAL_SURFACE.angleConvertState,
    applyTrigSeed: dormantNoop,
    buildTrigDraftForScreen: () => '',
    captureTrigonometrySurfaceState: () => INITIAL_SURFACE,
    cosineRuleState: INITIAL_SURFACE.cosineRuleState,
    currentTrigMenuIndex: 0,
    goBackInTrigonometry: openLauncher,
    isTrigDraftFocused: () => false,
    isTrigMenuOpen: false,
    loadTrigDraft: dormantNoop,
    loadTrigExample: dormantNoop,
    moveCurrentTrigMenuSelection: dormantNoop,
    openSelectedTrigMenuEntry: dormantNoop,
    openTrigScreen: openLauncher,
    periodPhaseState: INITIAL_SURFACE.periodPhaseState,
    resetCurrentTrigScreen: dormantNoop,
    resetTrigonometryRuntime: dormantNoop,
    restoreTrigHistoryEntry: openLauncher,
    restoreTrigonometrySurfaceState: dormantNoop,
    rightTriangleState: INITIAL_SURFACE.rightTriangleState,
    runTrigAction: dormantNoop,
    selectedTrigMenuEntry: undefined,
    setAngleConvertState: dormantNoop,
    setCosineRuleState: dormantNoop,
    setCurrentTrigMenuIndex: dormantNoop,
    setPeriodPhaseState: dormantNoop,
    setRightTriangleState: dormantNoop,
    setSineRuleState: dormantNoop,
    setSpecialAnglesExpression: dormantNoop,
    setTrigDraftState: dormantNoop,
    setTrigEquationState: dormantNoop,
    setTrigFunctionState: dormantNoop,
    setTrigIdentityState: dormantNoop,
    setTrigMenuSelection: dormantNoop,
    setTrigScreen: dormantNoop,
    sineRuleState: INITIAL_SURFACE.sineRuleState,
    specialAnglesExpression: INITIAL_SURFACE.specialAnglesExpression,
    trigDraftLatex: '',
    trigDraftState: INITIAL_SURFACE.trigDraftState,
    trigEditorIsEditable: false,
    trigEquationState: INITIAL_SURFACE.trigEquationState,
    trigFunctionState: INITIAL_SURFACE.trigFunctionState,
    trigIdentityState: INITIAL_SURFACE.trigIdentityState,
    trigLeafScreenForContext: (screen) => screen,
    trigMenuEntries: [],
    trigMenuFooterText: '',
    trigMenuSelection: INITIAL_SURFACE.trigMenuSelection,
    trigRouteMeta: null,
    trigScreen: INITIAL_SURFACE.trigScreen,
    trigStateSnapshot,
    trigTargetFormLabels: TARGET_FORM_LABELS,
    trigWorkbenchExpression: '',
    updateTrigDraft: dormantNoop,
  };
}
