// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { CanonicalMathValue } from './canonical-result-common';

/**
 * Canonical Equation answer: typed Equation outcomes and solution sets.
 *
 * Every mathematical component is a  math value (producer-proven standard MathJSON). Algebraic numbers are
 * never a custom head inside a math leaf: they are declared once in `roots` as binders and referenced by their
 * symbol. Semantics live in the typed fields, never in the title, error text or warnings.
 */
type CanonicalEquationMath = CanonicalMathValue;

/**
 * A root binder. An algebraic number names its polynomial by its place in the answer's `polynomials` (from 0), which it
 * shares with the other roots of that polynomial; the polynomial of an `indexed-real-root` is its own, in its symbol.
 */
type CanonicalEquationRootBinder =
  | {
      kind: 'real-algebraic';
      symbol: string;
      /** The unique root of the named polynomial with lo < root < hi, or root = lo = hi. */
      polynomial: number;
      lo: CanonicalEquationMath;
      hi: CanonicalEquationMath;
      /** A closed form (radicals) proven by the producer to equal the root. */
      form?: CanonicalEquationMath;
    }
  | {
      kind: 'complex-algebraic';
      symbol: string;
      /** The unique root of the named polynomial in the closed disk |z − (re + i·im)| ≤ radius. */
      polynomial: number;
      re: CanonicalEquationMath;
      im: CanonicalEquationMath;
      radius: CanonicalEquationMath;
      form?: CanonicalEquationMath;
    }
  | {
      kind: 'indexed-real-root';
      symbol: string;
      /**
       * The index-th real root (1 = smallest) of `polynomial`, whose coefficients may carry parameters, and inside a
       * cylindrical region the outer variables of the cell it bounds.
       */
      polynomial: CanonicalEquationMath;
      index: number;
      /** Optional rational isolating bounds (constant, possibly transcendental, coefficients). */
      lo?: CanonicalEquationMath;
      hi?: CanonicalEquationMath;
    }
  | {
      kind: 'isolated-real-root';
      symbol: string;
      /**
       * The unique real zero of `expression` (in the binder's own symbol) with lo < zero < hi, where the expression is
       * defined and strictly monotone on [lo, hi] and changes sign there (EQUATION-CERTIFIED-NUMERICS1).
       */
      expression: CanonicalEquationMath;
      lo: CanonicalEquationMath;
      hi: CanonicalEquationMath;
    }
  | {
      kind: 'isolated-real-point';
      /** One fresh symbol per coordinate, in the problem's target order; answers reference these. */
      symbols: string[];
      /**
       * The unique real solution of the square system `equations` (each = 0, written in `symbols`) in `box`, where
       * every equation is defined and continuously differentiable and the Krawczyk test proves exactly one
       * solution (EQUATION-CERTIFIED-NUMERICS1 PR B).
       */
      equations: CanonicalEquationMath[];
      box: Array<{ lo: CanonicalEquationMath; hi: CanonicalEquationMath }>;
    };

type CanonicalEquationCondition =
  | { kind: 'nonzero' | 'positive' | 'nonnegative' | 'in-domain'; expr: CanonicalEquationMath }
  | { kind: 'equal' | 'not-equal'; expr: CanonicalEquationMath; other: CanonicalEquationMath };

type CanonicalEquationEndpoint =
  | { kind: 'value'; value: CanonicalEquationMath }
  | { kind: 'infinity'; sign: 1 | -1 };

interface CanonicalEquationInterval {
  lo: CanonicalEquationEndpoint;
  hi: CanonicalEquationEndpoint;
  loClosed: boolean;
  hiClosed: boolean;
}

/**
 * A cell of a cylindrical region: an interval of its level's variable (a section is [v, v]), with ends in the outer
 * variables, and the cells of the next variable over it (absent: the remaining variables are free).
 */
interface CanonicalEquationRegionCell extends CanonicalEquationInterval {
  children?: CanonicalEquationRegionCell[];
}

interface CanonicalEquationRelation {
  op: 'eq' | 'ne' | 'lt' | 'le';
  lhs: CanonicalEquationMath;
  rhs: CanonicalEquationMath;
}

export type CanonicalEquationSet =
  | { kind: 'finite'; variables: string[]; points: CanonicalEquationMath[][] }
  | { kind: 'intervals'; variables: string[]; intervals: CanonicalEquationInterval[] }
  | { kind: 'cofinite'; variables: string[]; except: CanonicalEquationMath[][] }
  | { kind: 'union'; sets: CanonicalEquationSet[] }
  | { kind: 'case-tree'; cases: Array<{ conditions: CanonicalEquationCondition[]; set: CanonicalEquationSet }> }
  | {
      kind: 'periodic-set';
      variables: string[];
      period: CanonicalEquationMath;
      components: CanonicalEquationInterval[];
      range: CanonicalEquationInterval;
    }
  | {
      kind: 'interval-family';
      variables: string[];
      parameter: string;
      /** Decimal integer bounds on the parameter; absent means unbounded on that side. */
      from?: string;
      to?: string;
      lo: CanonicalEquationMath;
      hi: CanonicalEquationMath;
      loClosed: boolean;
      hiClosed: boolean;
    }
  | { kind: 'root-set'; variables: string[]; polynomial: CanonicalEquationMath }
  | {
      kind: 'periodic';
      variables: string[];
      values: CanonicalEquationMath[];
      integerParameters: string[];
      constraints: CanonicalEquationCondition[];
    }
  | {
      kind: 'parametric';
      variables: string[];
      values: CanonicalEquationMath[];
      freeParameters: string[];
      constraints: CanonicalEquationCondition[];
    }
  | {
      kind: 'reduced-form';
      targets: string[];
      relations: CanonicalEquationRelation[];
      conditions: CanonicalEquationCondition[];
    }
  /**
   * A region of ℝⁿ as nested cells (EQUATION-SEMIALGEBRAIC1): the first variable in one of `cells`, the next in one
   * of that cell's children, and so on. Cells of one list are disjoint and ascending.
   */
  | { kind: 'cylindrical'; variables: string[]; cells: CanonicalEquationRegionCell[] }
  /** A decided statement (EQUATION-SEMIALGEBRAIC1 PR B): every name is quantified; only with no targets. */
  | { kind: 'truth'; value: boolean };

type CanonicalEquationOutcome =
  | { kind: 'solved'; set: CanonicalEquationSet }
  | { kind: 'empty' }
  | { kind: 'undecided'; reason: string }
  /** `owner` names the gate that will decide this (e.g. EQUATION-CERTIFIED-NUMERICS1), or `unassigned`. */
  | { kind: 'incomplete'; owner: string; reason: string }
  | { kind: 'unsupported'; reason: string }
  /** A typed resource stop; `result-size` means the answer exists but exceeds the result bounds. */
  | { kind: 'stopped'; stop: 'work' | 'allocation' | 'cancelled' | 'result-size' };

/** A page row of a stored problem, as the binder takes it: a maths row, or a declaration with its fields. */
export type CanonicalEquationProblemRow =
  | { math: string }
  | { keyword: string; main: string; where?: string | null; meaning?: string | null };

/** A bound name of a stored problem: its kind and origin exactly as the bound-problem contract (version 2) writes them. */
interface CanonicalEquationProblemSymbol {
  key: string;
  display: string;
  kind: { k: string; id?: string; arity?: number; domain?: string | null };
  origin: { k: string; row?: number; rule?: string };
  target: boolean;
}

/**
 * The problem an Equation answer answered (W0B-2 CONTRACT1, docs/architecture/equation/w0b2-contract1-spec.md §3):
 * the rows as written, Solve for as chosen (`null`: automatic), the limits, and what the binder made of the rows (each
 * name's kind and origin, and the binding notes). Reading `rows` again with the binder named in `binder` gives the same
 * `symbols` and `notes`. Real/Complex and the resolved targets are the answer's own `domain` and `targets`.
 */
export interface CanonicalEquationProblem {
  contract: 'rezanova-equation/problem';
  version: 1;
  binder: { contract: 'rezanova-input/bound-problem'; version: 2; build: string };
  rows: CanonicalEquationProblemRow[];
  solveFor: string[] | null;
  limits: { work: number; allocation: number };
  symbols: CanonicalEquationProblemSymbol[];
  notes: { rule: string; row: number; text: string }[];
}

export interface CanonicalEquationPrimary {
  kind: 'equation-outcome';
  domain: 'real' | 'complex';
  targets: string[];
  parameters: string[];
  /**
   * The minimal polynomials of the algebraic roots, each once, in the order in which `roots` first names them: the
   * integer coefficients as decimal text, the constant term first (EQUATION-TIDY2). Absent when no root names one.
   */
  polynomials?: string[][];
  roots: CanonicalEquationRootBinder[];
  /**
   * Relations on the parameters only, entered beside the problem. When present, the outcome describes the
   * solutions for parameter values satisfying every assumption (cases ruled out by them are omitted).
   */
  assumptions?: CanonicalEquationRelation[];
  outcome: CanonicalEquationOutcome;
  /**
   * A summary only; derivations stay outside the document. An answer (solved, empty) passed the producer's own check
   * before projection: `independent` when the check proved it, `tested` when every part passed its tests and at least
   * one has no proof (EQUATION-CHECK1). Non-answers have nothing to verify. `rules` lists the transform rules used.
   */
  provenance: { verification: 'independent' | 'tested' | 'not-applicable'; rules: string[] };
  /** The problem it answered, for exact rebuilding (W0B-2 CONTRACT1); absent when it was too large to store. */
  problem?: CanonicalEquationProblem;
}
