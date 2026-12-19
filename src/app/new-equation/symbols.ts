// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { VirtualKeyboardLayout } from 'mathlive';
import type { PhoneExtra } from '../../lib/virtual-keyboard/phone-layout';
import { buildVirtualKeyboardLayouts } from '../../lib/virtual-keyboard/layouts';
import { createKeyboardContext } from '../../lib/virtual-keyboard/capabilities';

/**
 * The logic symbols New Equation rows accept (EQUATION-SEMIALGEBRAIC1), each with the words a tooltip shows: on its
 * keyboard key, and when the pointer rests on the symbol inside a typed row. New Equation only; the shared editor
 * and the other workspaces keep their keyboards.
 */
export interface LogicSymbol {
  /** The LaTeX commands MathLive reports for the symbol in a row (the first is what the key inserts). */
  readonly commands: readonly string[];
  readonly label: string;
  /** What the key inserts (#0 is the selection, #? a placeholder). */
  readonly insert: string;
  readonly tooltip: string;
}

export const LOGIC_SYMBOLS: readonly LogicSymbol[] = [
  { commands: ['\\land', '\\wedge'], label: '∧', insert: '\\land', tooltip: 'and (∧): both sides must hold, e.g. x > 0 ∧ y > 0' },
  { commands: ['\\lor', '\\vee'], label: '∨', insert: '\\lor', tooltip: 'or (∨): at least one side must hold, e.g. x < −1 ∨ x > 1' },
  { commands: ['\\neg', '\\lnot'], label: '¬', insert: '\\neg\\left(#0\\right)', tooltip: 'not (¬): the relation in the parentheses must fail, e.g. ¬(x² ≤ 1)' },
  { commands: ['\\forall'], label: '∀', insert: '\\forall #?:', tooltip: 'for all (∀): the row must hold for every real value of the named variable, e.g. ∀x: x² + ax + 1 > 0' },
  { commands: ['\\exists'], label: '∃', insert: '\\exists #?:', tooltip: 'there exists (∃): the row must hold for some real value of the named variable, e.g. ∃y: x² + y² < 1' },
];

/** The tooltip of a symbol as MathLive reports it (its LaTeX command), if it is one of the logic symbols. */
export function symbolTooltip(latex: string | undefined): string | undefined {
  const command = latex?.trim();
  return command ? LOGIC_SYMBOLS.find(s => s.commands.includes(command))?.tooltip : undefined;
}

/** The plain log key as the shared catalogue builds it, and Equation's base-10 key in its place. */
const PLAIN_LOG = '\\log\\left(#@\\right)';
export const LOG10_KEY = { label: 'log₁₀', insert: '\\log_{10}\\left(#@\\right)', tooltip: 'Base-10 logarithm (a plain log is the natural logarithm)' };

/**
 * Equation's keypad has log₁₀ in place of log, because a plain log means the natural logarithm in the input language
 * (language spec §10, §15; W0B-1 WIRING1). The shared catalogue is unchanged, so other pages keep their keys.
 */
function withLog10(layouts: VirtualKeyboardLayout[]): VirtualKeyboardLayout[] {
  return layouts.map(layout => (typeof layout === 'object' && 'rows' in layout && Array.isArray(layout.rows)
    ? { ...layout, rows: layout.rows.map(row => row.map(key => (typeof key === 'object' && key.insert === PLAIN_LOG ? { ...key, ...LOG10_KEY } : key))) }
    : layout));
}

/** The Equation keyboard pages, then a Logic page with ∧ ∨ ¬ and parentheses. */
export function newEquationKeyboardLayouts(): VirtualKeyboardLayout[] {
  const logic: VirtualKeyboardLayout = {
    id: 'new-equation-logic',
    label: '∧∨¬∀',
    tooltip: 'Logic: and, or, not, for all, there exists',
    displayEditToolbar: true,
    rows: [
      LOGIC_SYMBOLS.map(s => ({ latex: s.insert, label: s.label, tooltip: s.tooltip })),
      [
        { latex: '\\left(#0\\right)', label: '( )', tooltip: 'parentheses' },
        { latex: '<', label: '<' }, { latex: '\\le', label: '≤' }, { latex: '>', label: '>' }, { latex: '\\ge', label: '≥' },
        { latex: '=', label: '=' }, { latex: '\\ne', label: '≠' },
      ],
    ],
  };
  return [...withLog10(buildVirtualKeyboardLayouts(createKeyboardContext('equation'))), logic];
}

/**
 * The extra names Equation reads and solves, for the phone keyboard's long-press keys (OFFLINE1 decisions 23–24; each
 * tested on the page on 2026-12-19). Not here because the solver refuses them for now: ±, ≈, ≡, ⇒, ⇔, ∈ and the set
 * symbols, a prime, floor, ceil, min, max, gcd, lcm and sgn.
 */
export const EQUATION_PHONE_EXTRAS: readonly PhoneExtra[] = ['inverse-trig', 'hyperbolic', 'reciprocal-trig', 'exp', 'dot', 'imaginary', 'degree'];
