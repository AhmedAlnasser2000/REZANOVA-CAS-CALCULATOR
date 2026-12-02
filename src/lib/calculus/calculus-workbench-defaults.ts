/** Plain starting values of this locked workspace, kept apart from its serializer so startup never loads it (W0-PREP). */
import { DEFAULT_DERIVATIVE_VARIABLE } from './derivative-target';
import type {
  DerivativePointWorkbenchState,
  DerivativeWorkbenchState,
  IntegralWorkbenchState,
  LimitWorkbenchState,
} from '../../types/calculator';

export const DEFAULT_DERIVATIVE_WORKBENCH: DerivativeWorkbenchState = {
  bodyLatex: '',
  variable: DEFAULT_DERIVATIVE_VARIABLE,
};

export const DEFAULT_DERIVATIVE_POINT_WORKBENCH: DerivativePointWorkbenchState = {
  bodyLatex: '',
  point: '',
  variable: DEFAULT_DERIVATIVE_VARIABLE,
};

export const DEFAULT_INTEGRAL_WORKBENCH: IntegralWorkbenchState = {
  kind: 'indefinite',
  bodyLatex: '',
  lower: '0',
  upper: '1',
};

export const DEFAULT_LIMIT_WORKBENCH: LimitWorkbenchState = {
  bodyLatex: '',
  target: '0',
  direction: 'two-sided',
  targetKind: 'finite',
};
