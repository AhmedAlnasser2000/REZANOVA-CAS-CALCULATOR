// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { nextDown, nextUp } from '../../numeric/directed-rounding';
import type { GraphExpressionIR, GraphFeatureValueV1 } from '../contracts';
import { defaultPtxSolverPort, type PtxEnclosure, type PtxRealFunction } from '../ptx';
import { graphAnalysisExactForm } from './result-document';

// What is really known of a value the interface shows (GRAPH-TRUTH1): exact when it is rational arithmetic,
// approximate with a bound when a guaranteed range proves the bound, and approximate without a bound otherwise.
// A bound is never assumed.

type Parameters = Readonly<Record<string, number>>;
type ExactForm = { value: number; latex: string; mathJson: number | unknown[] };

function substitute(node: unknown, variable: string, value: unknown): unknown {
  if (node === variable) return value;
  return Array.isArray(node) ? node.map((child, index) => (index === 0 ? child : substitute(child, variable, value))) : node;
}

function uses(node: unknown, symbol: string): boolean {
  return node === symbol || (Array.isArray(node) && node.slice(1).some((child) => uses(child, symbol)));
}

/** The exact real root nearest `near` of node = 0 in `variable`, when node is a polynomial there with an exact form. */
export function graphExactRootNear(node: unknown, variable: string, near: number, parameters: Parameters): ExactForm | null {
  const tolerance = 1e-9 * Math.max(1, Math.abs(near));
  const root = defaultPtxSolverPort().realPolynomialRoots(node, variable, parameters)
    ?.find((candidate) => candidate.exact && candidate.form && Math.abs(candidate.value - near) <= tolerance);
  return root?.form ? { value: root.value, ...root.form } : null;
}

/** A constant expression in rational arithmetic, exactly: the root of t = node. Null for anything else (√2, π, sin 1). */
export function graphExactConstant(node: unknown, parameters: Parameters): ExactForm | null {
  const root = defaultPtxSolverPort().realPolynomialRoots(['Add', 't', ['Negate', node]], 't', parameters)?.[0];
  return root?.exact && root.form ? { value: root.value, ...root.form } : null;
}

const exactValue = (form: ExactForm): GraphFeatureValueV1 => ({ kind: 'exact', value: graphAnalysisExactForm(form.value, form) });

/** The middle of a guaranteed range with the bound the range proves; null when the range proves nothing. */
export function graphRangeValue(range: PtxEnclosure | undefined): Extract<GraphFeatureValueV1, { kind: 'approximate' }> | null {
  if (!range || range.defined !== 2 || !Number.isFinite(range.lo) || !Number.isFinite(range.hi)) return null;
  const value = range.lo + (range.hi - range.lo) / 2;
  return { kind: 'approximate', value, errorBound: nextUp(Math.max(range.hi - value, value - range.lo)) };
}

/** The guaranteed range of a constant expression. */
export function graphConstantRange(node: unknown, parameters: Parameters): PtxEnclosure | undefined {
  if (Number.isSafeInteger(node)) return { lo: node as number, hi: node as number, defined: 2, continuous: true, smooth: true };
  // A plain number may be a decimal the double only approximates: one step on each side holds it.
  if (typeof node === 'number') return { lo: nextDown(node), hi: nextUp(node), defined: 2, continuous: true, smooth: true };
  const freeSymbols = Object.keys(parameters).filter((symbol) => uses(node, symbol));
  const constant = defaultPtxSolverPort().realFunction({ mathJson: node, freeSymbols } as unknown as GraphExpressionIR, 't', parameters);
  return constant?.enclose?.(0, 0).value;
}

/** A constant expression: exact, or within the bound of its guaranteed range; null when neither holds. */
export function graphConstantValue(node: unknown, parameters: Parameters): GraphFeatureValueV1 | null {
  const exact = graphExactConstant(node, parameters);
  return exact ? exactValue(exact) : graphRangeValue(graphConstantRange(node, parameters));
}

/**
 * f at a place known exactly (`mathJson`) or to within `errorBound`: exact in rational arithmetic, else from f's
 * guaranteed range over every x the place can be. `value` is what the caller computed, returned without a bound
 * when nothing is proved.
 */
export function graphValueAt(input: { f: PtxRealFunction | null; expression: unknown; variable: string; parameters: Parameters;
  at: { value: number; errorBound?: number; mathJson?: unknown }; value: number }): GraphFeatureValueV1 {
  const { at, f } = input;
  if (at.mathJson !== undefined) {
    const exact = graphExactConstant(substitute(input.expression, input.variable, at.mathJson), input.parameters);
    if (exact) return exactValue(exact);
  }
  const place = at.mathJson !== undefined ? graphConstantRange(at.mathJson, input.parameters)
    : at.errorBound !== undefined ? { lo: nextDown(at.value - at.errorBound), hi: nextUp(at.value + at.errorBound), defined: 2 as const } : undefined;
  const range = place?.defined === 2 ? f?.enclose?.(place.lo, place.hi).value : undefined;
  return graphRangeValue(range) ?? { kind: 'approximate', value: input.value };
}

/** The exact x of the turning point of a quadratic f: the root of f(x + 1) − f(x − 1), which is linear. */
export function graphExactVertex(expression: unknown, variable: string, near: number, parameters: Parameters) {
  const shifted = (by: number) => substitute(expression, variable, ['Add', variable, by]);
  return graphExactRootNear(['Add', shifted(1), ['Negate', shifted(-1)]], variable, near, parameters);
}

/**
 * f(x, y) at a place given by two decimals: exact in rational arithmetic, else within the guaranteed range over every
 * double that place can be, else as computed, without a bound. Null where f has no value.
 */
export function graphValueAtPlace(expression: GraphExpressionIR, place: { x: number; y: number }, parameters: Parameters): GraphFeatureValueV1 | null {
  const exact = graphExactConstant(substitute(substitute(expression.mathJson, 'x', place.x), 'y', place.y), parameters);
  if (exact) return exactValue(exact);
  const F = defaultPtxSolverPort().planeFunction(expression, { mathJson: 0, freeSymbols: [] } as unknown as GraphExpressionIR, parameters);
  const value = F?.(place.x, place.y);
  if (!F || value === undefined) return null;
  const [x, y] = [graphConstantRange(place.x, {})!, graphConstantRange(place.y, {})!];
  const range = F.enclose?.({ xMin: x.lo, xMax: x.hi, yMin: y.lo, yMax: y.hi }).value;
  // A range without an end at a single place is a pole, which the double beside it only missed: tan 1.5707963267948966.
  if (range && !(Number.isFinite(range.lo) && Number.isFinite(range.hi))) return null;
  // A range that holds one whole number and nothing else is that number, such as ⌊1.5⌋.
  if (range?.defined === 2 && range.lo === range.hi && Number.isSafeInteger(range.lo)) return exactValue({ value: range.lo + 0, latex: String(range.lo + 0), mathJson: range.lo + 0 });
  return graphRangeValue(range) ?? { kind: 'approximate', value };
}
