/** Plain starting values of this locked workspace, kept apart from its serializer so startup never loads it (W0-PREP). */
import { DEFAULT_INTEGRAL_VARIABLE } from './integral-variable';
import type {
  CalculusDefiniteIntegralState,
  CalculusFiniteLimitState,
  CalculusImproperIntegralState,
  CalculusInfiniteLimitState,
  CalculusIndefiniteIntegralState,
  CalculusLimitState,
  LaplaceTransformState,
  NumericIvpState,
  FirstOrderOdeState,
  ImplicitDerivativeState,
  PartialDerivativeWorkbenchState,
  SecondOrderOdeState,
  SeriesState,
} from '../../../types/calculator';

export const DEFAULT_CALCULUS_INDEFINITE_INTEGRAL_STATE: CalculusIndefiniteIntegralState = {
  bodyLatex: '',
  integrationVariable: DEFAULT_INTEGRAL_VARIABLE,
};

export const DEFAULT_CALCULUS_DEFINITE_INTEGRAL_STATE: CalculusDefiniteIntegralState = {
  bodyLatex: '',
  integrationVariable: DEFAULT_INTEGRAL_VARIABLE,
  lower: '0',
  upper: '1',
};

export const DEFAULT_CALCULUS_IMPROPER_INTEGRAL_STATE: CalculusImproperIntegralState = {
  bodyLatex: '',
  integrationVariable: DEFAULT_INTEGRAL_VARIABLE,
  lowerKind: 'finite',
  lower: '0',
  upperKind: 'posInfinity',
  upper: '1',
};

export const DEFAULT_CALCULUS_FINITE_LIMIT_STATE: CalculusFiniteLimitState = {
  bodyLatex: '',
  target: '0',
  direction: 'two-sided',
};

export const DEFAULT_CALCULUS_INFINITE_LIMIT_STATE: CalculusInfiniteLimitState = {
  bodyLatex: '',
  targetKind: 'posInfinity',
};

export const DEFAULT_CALCULUS_LIMIT_STATE: CalculusLimitState = {
  requestLatex: '',
};

export const DEFAULT_MACLAURIN_STATE: SeriesState = {
  bodyLatex: '',
  kind: 'maclaurin',
  center: '0',
  order: 5,
};

export const DEFAULT_TAYLOR_STATE: SeriesState = {
  bodyLatex: '',
  kind: 'taylor',
  center: '1',
  order: 4,
};

export const DEFAULT_LAPLACE_TRANSFORM_STATE: LaplaceTransformState = {
  bodyLatex: '',
};

export const DEFAULT_PARTIAL_DERIVATIVE_STATE: PartialDerivativeWorkbenchState = {
  bodyLatex: '',
  variable: 'x',
};

export const DEFAULT_IMPLICIT_DERIVATIVE_STATE: ImplicitDerivativeState = {
  relationLatex: '',
  independentVariable: 'x',
  dependentVariable: 'y',
};

export const DEFAULT_FIRST_ORDER_ODE_STATE: FirstOrderOdeState = {
  lhsLatex: '\\frac{dy}{dx}',
  rhsLatex: 'xy',
  classification: 'separable',
};

export const DEFAULT_SECOND_ORDER_ODE_STATE: SecondOrderOdeState = {
  a2: '1',
  a1: '0',
  a0: '1',
  forcingLatex: '0',
};

export const DEFAULT_NUMERIC_IVP_STATE: NumericIvpState = {
  bodyLatex: 'x+y',
  x0: '0',
  y0: '1',
  xEnd: '1',
  step: '0.1',
  method: 'rk4',
};
