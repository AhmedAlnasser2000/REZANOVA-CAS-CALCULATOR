import type {
  AngleConvertState,
  CosineRuleState,
  RightTriangleState,
  SineRuleState,
  TrigEquationState,
  TrigFunctionState,
  TrigIdentityState,
  TrigPeriodPhaseState,
  TrigScreen,
} from '../../types/calculator';
import {
  DEFAULT_TRIG_FUNCTION_STATE,
  DEFAULT_TRIG_IDENTITY_STATE,
  DEFAULT_TRIG_EQUATION_STATE,
  DEFAULT_RIGHT_TRIANGLE_STATE,
  DEFAULT_SINE_RULE_STATE,
  DEFAULT_COSINE_RULE_STATE,
  DEFAULT_ANGLE_CONVERT_STATE,
  DEFAULT_TRIG_PERIOD_PHASE_STATE,
} from './defaults';
export {
  DEFAULT_TRIG_FUNCTION_STATE,
  DEFAULT_TRIG_IDENTITY_STATE,
  DEFAULT_TRIG_EQUATION_STATE,
  DEFAULT_RIGHT_TRIANGLE_STATE,
  DEFAULT_SINE_RULE_STATE,
  DEFAULT_COSINE_RULE_STATE,
  DEFAULT_ANGLE_CONVERT_STATE,
  DEFAULT_TRIG_PERIOD_PHASE_STATE,
  TRIG_TARGET_FORM_LABELS,
} from './defaults';
import { buildTrigStructuredDraft, serializeTrigRequest } from './serializer';

export function buildRightTriangleLatex(state: RightTriangleState) {
  return serializeTrigRequest({
    kind: 'rightTriangle',
    knownSideA: state.knownSideA,
    knownSideB: state.knownSideB,
    knownSideC: state.knownSideC,
    knownAngleA: state.knownAngleA,
    knownAngleB: state.knownAngleB,
  });
}

export function buildSineRuleLatex(state: SineRuleState) {
  return serializeTrigRequest({
    kind: 'sineRule',
    sideA: state.sideA,
    sideB: state.sideB,
    sideC: state.sideC,
    angleA: state.angleA,
    angleB: state.angleB,
    angleC: state.angleC,
  });
}

export function buildCosineRuleLatex(state: CosineRuleState) {
  return serializeTrigRequest({
    kind: 'cosineRule',
    sideA: state.sideA,
    sideB: state.sideB,
    sideC: state.sideC,
    angleA: state.angleA,
    angleB: state.angleB,
    angleC: state.angleC,
  });
}

export function buildAngleConvertLatex(state: AngleConvertState) {
  return serializeTrigRequest({
    kind: 'angleConvert',
    valueLatex: state.value,
    from: state.from,
    to: state.to,
  });
}

export function buildTrigInputLatex(
  screen: TrigScreen,
  state: {
    trigFunction: TrigFunctionState;
    trigIdentity: TrigIdentityState;
    trigEquation: TrigEquationState;
    rightTriangle: RightTriangleState;
    sineRule: SineRuleState;
    cosineRule: CosineRuleState;
    angleConvert: AngleConvertState;
    periodPhase: TrigPeriodPhaseState;
    specialAnglesExpression: string;
  },
) {
  return buildTrigStructuredDraft(screen, state);
}

export function defaultTrigDraftForScreen(screen: TrigScreen) {
  if (screen === 'functions') {
    return DEFAULT_TRIG_FUNCTION_STATE.expressionLatex;
  }

  if (screen === 'identitySimplify' || screen === 'identityConvert') {
    return DEFAULT_TRIG_IDENTITY_STATE.expressionLatex;
  }

  if (screen === 'equationSolve') {
    return DEFAULT_TRIG_EQUATION_STATE.equationLatex;
  }

  if (screen === 'specialAngles') {
    return '\\cos\\left(\\frac{\\pi}{3}\\right)';
  }

  if (screen === 'periodPhase') {
    return DEFAULT_TRIG_PERIOD_PHASE_STATE.expressionLatex;
  }

  return buildTrigStructuredDraft(screen, {
    trigFunction: DEFAULT_TRIG_FUNCTION_STATE,
    trigIdentity: DEFAULT_TRIG_IDENTITY_STATE,
    trigEquation: DEFAULT_TRIG_EQUATION_STATE,
    rightTriangle: DEFAULT_RIGHT_TRIANGLE_STATE,
    sineRule: DEFAULT_SINE_RULE_STATE,
    cosineRule: DEFAULT_COSINE_RULE_STATE,
    angleConvert: DEFAULT_ANGLE_CONVERT_STATE,
    periodPhase: DEFAULT_TRIG_PERIOD_PHASE_STATE,
    specialAnglesExpression: '\\cos\\left(\\frac{\\pi}{3}\\right)',
  });
}
