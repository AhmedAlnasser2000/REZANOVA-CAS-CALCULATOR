import type { AngleUnit, LimitDirection, LimitTargetKind, ModeId, OutputStyle } from './mode-types';
export type CalculusResultKind = 'symbolic' | 'numeric-fallback' | 'rule-based-symbolic';

export type CalculusResultOrigin =
  | 'symbolic'
  | 'rule-based-symbolic'
  | 'heuristic-symbolic'
  | 'numeric-fallback';

export type CalculusIntegrationStrategy =
  | 'direct-rule'
  | 'inverse-trig'
  | 'derivative-ratio'
  | 'partial-fractions'
  | 'u-substitution'
  | 'integration-by-parts'
  | 'affine-linear'
  | 'compute-engine';

export type CalculusDerivativeStrategy =
  | 'direct-rule'
  | 'chain-rule'
  | 'product-rule'
  | 'quotient-rule'
  | 'general-power'
  | 'function-power'
  | 'inverse-trig'
  | 'inverse-hyperbolic'
  | 'compute-engine';

export type TrigResultOrigin =
  | 'symbolic'
  | 'exact-special-angle'
  | 'numeric'
  | 'triangle-solver';

export type GeometryResultOrigin =
  | 'geometry-formula'
  | 'geometry-coordinate';

export type SymbolicResultOrigin =
  | 'symbolic-engine'
  | 'rule-based-symbolic'
  | 'compute-engine'
  | 'heuristic-symbolic'
  | 'numeric-fallback';

export type ResultOrigin =
  | CalculusResultKind
  | CalculusResultOrigin
  | SymbolicResultOrigin
  | TrigResultOrigin
  | GeometryResultOrigin;
export type TransferTarget = 'calculate' | 'equation';

export type CanonicalizationChangeKind =
  | 'function-token'
  | 'constant-token'
  | 'derivative-token'
  | 'delimiter-normalization'
  | 'integral-bounds-token'
  | 'operator-token';

export type CanonicalizationChange = {
  kind: CanonicalizationChangeKind;
  before: string;
  after: string;
};

export type CanonicalizationResult =
  | {
      ok: true;
      originalLatex: string;
      canonicalLatex: string;
      changes: CanonicalizationChange[];
    }
  | {
      ok: false;
      originalLatex: string;
      error: string;
    };

export type MathDocument = {
  latex: string;
  mathJson?: unknown;
};

export type CalculateAction = 'evaluate' | 'simplify' | 'factor' | 'expand';
export type EquationAction = 'solve';

export type EvaluateRequest = {
  mode: ModeId;
  document: MathDocument;
  angleUnit: AngleUnit;
  outputStyle: OutputStyle;
  variables: Record<string, string>;
  calculusOptions?: {
    limitDirection?: LimitDirection;
    limitTargetKind?: LimitTargetKind;
  };
};
