/** Plain starting values of this locked workspace, kept apart from its serializer so startup never loads it (W0-PREP). */
import type {
  AngleConvertState,
  CosineRuleState,
  RightTriangleState,
  SineRuleState,
  TrigEquationState,
  TrigFunctionState,
  TrigIdentityState,
  TrigPeriodPhaseState,
} from '../../types/calculator';

export const DEFAULT_TRIG_FUNCTION_STATE: TrigFunctionState = {
  expressionLatex: '\\sin\\left(30\\right)',
};

export const DEFAULT_TRIG_IDENTITY_STATE: TrigIdentityState = {
  expressionLatex: '\\sin^2\\left(x\\right)+\\cos^2\\left(x\\right)',
  targetForm: 'simplified',
};

export const DEFAULT_TRIG_EQUATION_STATE: TrigEquationState = {
  equationLatex: '\\sin\\left(x\\right)=\\frac{1}{2}',
  variable: 'x',
  angleUnit: 'deg',
};

export const DEFAULT_RIGHT_TRIANGLE_STATE: RightTriangleState = {
  knownSideA: '3',
  knownSideB: '4',
  knownSideC: '',
  knownAngleA: '',
  knownAngleB: '',
};

export const DEFAULT_SINE_RULE_STATE: SineRuleState = {
  sideA: '7',
  sideB: '10',
  sideC: '',
  angleA: '30',
  angleB: '',
  angleC: '',
};

export const DEFAULT_COSINE_RULE_STATE: CosineRuleState = {
  sideA: '5',
  sideB: '7',
  sideC: '',
  angleA: '',
  angleB: '',
  angleC: '60',
};

export const DEFAULT_ANGLE_CONVERT_STATE: AngleConvertState = {
  value: '30',
  from: 'deg',
  to: 'rad',
};

export const DEFAULT_TRIG_PERIOD_PHASE_STATE: TrigPeriodPhaseState = {
  expressionLatex: '2\\sin\\left(3x-\\pi\\right)+1',
  variable: 'x',
};

export const TRIG_TARGET_FORM_LABELS: Record<TrigIdentityState['targetForm'], string> = {
  simplified: 'Simplified',
  productToSum: 'Product to Sum',
  sumToProduct: 'Sum to Product',
  doubleAngle: 'Double Angle',
  halfAngle: 'Half Angle',
};

export const DEFAULT_SPECIAL_ANGLES_EXPRESSION = '\\cos\\left(\\frac{\\pi}{3}\\right)';
