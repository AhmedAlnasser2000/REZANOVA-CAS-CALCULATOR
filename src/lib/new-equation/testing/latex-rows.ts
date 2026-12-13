// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { ComputeEngine } from '@cortex-js/compute-engine';

import type { RowInput } from '../../input-language/contract';
import type { EquationRow } from '../bridge';
import { isBlankLatex, logicLeaves, RELATIONS, RowError, SYMBOL, type ParsedRow, type RelationSign } from '../rows';

export { autoTargets, checkRows, isAssumption, pickOrder, type ParsedRow, type RelationSign, type RowCheck } from '../rows';

/**
 * TEST AND TOOL CODE ONLY (W0B-1 WIRING1, user decision 2026-12-05): the Equation page reads its rows with the input
 * binder; this Compute Engine reader stays so the solver's own tests and tools can write problems as LaTeX. A unit test
 * fails if the page, its runtime or either worker can reach this file.
 *
 * New Equation rows: one relation per row (or relations combined with ∧, ∨, ¬, ∀ and ∃), read from the editor's LaTeX by Compute Engine in raw form (numbers
 * kept as exact decimal text). The MathJSON is then put in the shape the Equation core reads:
 * - implicit products become Multiply (2x, xy);
 * - e and i are the constants e and i (as on a calculator keypad);
 * - parse errors, several items in one row and a row without a relation sign are row errors.
 * This module reads input only; it never interprets rendered output.
 */
const CONSTANTS = new Set(['Pi', 'ExponentialE', 'ImaginaryUnit', 'Half', 'GoldenRatio']);
const RENAMED: Readonly<Record<string, string>> = { e: 'ExponentialE', i: 'ImaginaryUnit' };

let engine: ComputeEngine | undefined;
const ce = () => (engine ??= new ComputeEngine());

const record = (v: unknown): v is Record<string, unknown> => v !== null && typeof v === 'object' && !Array.isArray(v);

/** The raw MathJSON in plain form ({fn}/{sym} unwrapped), with the renames above; explicit stack. */
function shape(raw: unknown, symbols: Set<string>): unknown {
  type Frame = { items: unknown[]; out: unknown[] };
  const leaf = (v: unknown): { done: unknown } | { items: unknown[] } => {
    if (record(v) && Array.isArray(v.fn)) v = v.fn;
    if (record(v) && typeof v.sym === 'string') v = v.sym;
    if (typeof v === 'string') {
      const name = RENAMED[v] ?? v;
      if (!CONSTANTS.has(name) && name === v) {
        if (!SYMBOL.test(v)) throw new RowError(`Use Latin letters for names (${v} is not supported).`);
        symbols.add(v);
      }
      return { done: name };
    }
    if (record(v) && typeof v.str === 'string') throw new RowError('Text is not part of an equation.');
    if (!Array.isArray(v)) return { done: v };
    const head = record(v[0]) && typeof v[0].sym === 'string' ? v[0].sym : v[0];
    if (head === 'Error') throw new RowError('This row is incomplete.');
    if (head === 'Sequence') throw new RowError('Write one relation per row.');
    return { items: [head === 'InvisibleOperator' ? 'Multiply' : head, ...v.slice(1)] };
  };
  const first = leaf(raw);
  if ('done' in first) return first.done;
  const stack: Frame[] = [{ items: first.items, out: [first.items[0]] }];
  for (;;) {
    const top = stack[stack.length - 1];
    if (top.out.length < top.items.length) {
      const next = leaf(top.items[top.out.length]);
      if ('done' in next) top.out.push(next.done); else stack.push({ items: next.items, out: [next.items[0]] });
      continue;
    }
    stack.pop();
    if (stack.length === 0) return top.out;
    stack[stack.length - 1].out.push(top.out);
  }
}

/** Whether a row holds nothing (spacing and placeholders only); exactly the rows `parseRow` reads as empty. */
export const isBlankRow = isBlankLatex;

/** Read one row. Slow on some unfinished rows (Compute Engine's error recovery): the page reads rows in a worker. */
export function parseRow(latex: string): ParsedRow {
  if (isBlankRow(latex)) return { kind: 'empty' };
  try {
    const raw = ce().parse(latex, { form: 'raw', parseNumbers: 'decimal' }).toMathJson({ shorthands: [], fractionalDigits: 'max', prettify: false });
    const symbols = new Set<string>();
    const json = shape(raw, symbols);
    const { leaves, bound, logic } = logicLeaves(json);
    const signs = leaves.map(p => (Array.isArray(p) && typeof p[0] === 'string' ? RELATIONS[p[0]] : undefined));
    if (signs.some(s => s === undefined)) return { kind: 'error', message: 'Add a relation sign: =, ≠, <, ≤, > or ≥.' };
    const free = [...symbols].filter(v => !bound.includes(v)).sort();
    return logic ? { kind: 'relation', json, symbols: free, signs: signs as RelationSign[], logic: true, bound } : { kind: 'relation', json, symbols: free, signs: signs as RelationSign[] };
  } catch (e) {
    if (e instanceof RowError) return { kind: 'error', message: e.message };
    if (e instanceof RangeError) return { kind: 'error', message: 'This row is nested too deeply to read.' };
    return { kind: 'error', message: 'This row could not be read.' };
  }
}


/** LaTeX rows as a solver request's rows and page input: each readable row with its index; blank rows are skipped. */
export function equationRows(latex: readonly string[]): { rows: EquationRow[]; input: RowInput[] } {
  const rows: EquationRow[] = [];
  latex.forEach((text, source) => {
    const row = parseRow(text);
    if (row.kind === 'error') throw new Error(`row ${source + 1} could not be read: ${row.message}`);
    if (row.kind === 'relation') rows.push({ ...row, source });
  });
  return { rows, input: latex.map(math => ({ math })) };
}
