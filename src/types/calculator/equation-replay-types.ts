// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { PolynomialEquationView } from './mode-types';
import type {
  ComplexSolveRegion,
  NumericSolveInterval,
} from './solver-types';

// Historic Equation system records stored numbers. New MathLive cells preserve
// their authored scalar LaTex while replaying those numeric records unchanged.
export type EquationSystemCell = string | number;

export type EquationReplayTarget =
  | {
      screen: 'symbolic';
      equationLatex: string;
      equationSolveTarget?: string | null;
      complexRegion?: ComplexSolveRegion;
      numericInterval?: NumericSolveInterval;
    }
  | {
      screen: PolynomialEquationView;
      coefficients: number[];
      equationLatex: string;
    }
  | {
      screen: 'linear2' | 'linear3';
      equationLatex: string;
      system?: EquationSystemCell[][];
    }
  | {
      screen: 'polynomialSystem2';
      equationLatex: string;
      polynomialSystem2Latex: [string, string];
    };

export type EquationReplaySeed =
  | {
      screen: 'symbolic';
      equationLatex: string;
      equationSolveTarget?: string | null;
      complexRegion?: ComplexSolveRegion;
      numericInterval?: NumericSolveInterval;
    }
  | {
      screen: PolynomialEquationView;
      coefficients: number[];
      equationLatex: string;
    }
  | {
      screen: 'linear2' | 'linear3';
      equationLatex: string;
      system: EquationSystemCell[][];
    }
  | {
      screen: 'polynomialSystem2';
      equationLatex: string;
      polynomialSystem2Latex: [string, string];
    };
