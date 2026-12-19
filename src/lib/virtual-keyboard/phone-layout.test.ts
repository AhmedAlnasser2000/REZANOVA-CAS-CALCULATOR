// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import type { VirtualKeyboardLayout } from 'mathlive';
import { newEquationKeyboardLayouts, EQUATION_PHONE_EXTRAS } from '../../app/new-equation/symbols';
import { createKeyboardContext } from './capabilities';
import { buildVirtualKeyboardLayouts } from './layouts';
import {
  GRAPH_PHONE_EXTRAS, PHONE_FUNCTIONS_LAYER, PHONE_KEYS_ACROSS, PHONE_KEYS_LAYER, PHONE_LETTERS_LAYER,
  phoneFunctionRows, phoneKeyboardLayouts, phoneKeyRows, phoneLetterRows, plainLabel, withCornerMark, type PhoneExtra, type PhoneKeycap,
} from './phone-layout';

type Key = string | PhoneKeycap;
// MathLive's own widths for the shortcut keys used here, unless the key sets one.
const SHORTCUT_WIDTH: Record<string, number> = { '[backspace]': 1.5, '[return]': 1.5, '[shift]': 1.5, '[left]': 1, '[right]': 1 };
const width = (key: Key): number => typeof key === 'string' ? SHORTCUT_WIDTH[key] ?? 1 : key.width ?? SHORTCUT_WIDTH[key.label ?? ''] ?? 1;
const across = (row: readonly Key[]): number => row.reduce((sum, key) => sum + width(key), 0);
const labels = (rows: readonly (readonly Key[])[]): string[][] => rows.map((row) => row.map(plainLabel));
const find = (rows: readonly (readonly Key[])[], label: string) => rows.flat().find((key) => plainLabel(key) === label) as PhoneKeycap | undefined;
const hiddenLabels = (key: PhoneKeycap | undefined): string[] => (Array.isArray(key?.variants) ? key.variants : []).map(plainLabel);
const set = (extras: readonly PhoneExtra[]) => new Set(extras);

describe('the phone keyboard (OFFLINE1 decisions 21–25)', () => {
  it('holds a whole equation on its first page: 5 rows, each exactly 8 keys across', () => {
    const rows = phoneKeyRows();
    expect(rows).toHaveLength(5);
    expect(rows.map(across)).toEqual([8, 8, 8, 8, 8]);
    expect(labels(rows)).toEqual([
      ['x', 'y', '(', ')', '=', '<', '>', '[backspace]'],
      ['7', '8', '9', '÷', 'a/b', 'xⁿ', 'x²', '√'],
      ['4', '5', '6', '×', 'π', 'e', '|x|', ','],
      ['1', '2', '3', '−', '[left]', '[right]', '[return]'],
      ['0', '.', 'Ans', '+', 'space', '∞', 'abc'],
    ]);
  });

  it('hides the relatives of a key behind it, and marks the key with the first of them', () => {
    const rows = phoneKeyRows();
    expect(hiddenLabels(find(rows, 'x'))).toEqual(['a', 'b', 'c', 'n', 't']);
    expect(hiddenLabels(find(rows, '='))).toEqual(['≠']);
    expect(hiddenLabels(find(rows, '<'))).toEqual(['≤']);
    expect(hiddenLabels(find(rows, '>'))).toEqual(['≥']);
    expect(hiddenLabels(find(rows, '√'))).toEqual(['ⁿ√']);
    expect(find(rows, '=')?.label).toBe('=<span class="rz-more" aria-hidden="true">≠</span>');
    // A key that hides nothing has no mark.
    expect(find(rows, '(')?.label).toBe('(');
    expect(withCornerMark({ label: 'q', insert: 'q' }).label).toBe('q');
  });

  it('gives a workspace only the extra names it reads', () => {
    const none = phoneKeyRows();
    expect(hiddenLabels(find(none, '×'))).toEqual([]);
    expect(hiddenLabels(find(none, 'e'))).toEqual([]);
    expect(hiddenLabels(find(none, 'π'))).toEqual([]);
    const equation = phoneKeyRows(set(EQUATION_PHONE_EXTRAS));
    expect(hiddenLabels(find(equation, '×'))).toEqual(['·']);
    expect(hiddenLabels(find(equation, 'e'))).toEqual(['i']);
    expect(hiddenLabels(find(equation, 'π'))).toEqual(['°']);
    // Graphing draws no i and no degree sign.
    const graph = phoneKeyRows(set(GRAPH_PHONE_EXTRAS));
    expect(hiddenLabels(find(graph, '×'))).toEqual(['·']);
    expect(hiddenLabels(find(graph, 'e'))).toEqual([]);
    expect(hiddenLabels(find(graph, 'π'))).toEqual([]);

    const equationFunctions = phoneFunctionRows(newEquationKeyboardLayouts(), set(EQUATION_PHONE_EXTRAS));
    expect(hiddenLabels(find(equationFunctions, 'sin'))).toEqual(['sin⁻¹', 'sinh', 'csc']);
    expect(hiddenLabels(find(equationFunctions, 'cos'))).toEqual(['cos⁻¹', 'cosh', 'sec']);
    expect(hiddenLabels(find(equationFunctions, 'tan'))).toEqual(['tan⁻¹', 'tanh', 'cot']);
    expect(hiddenLabels(find(equationFunctions, 'ln'))).toEqual(['eˣ']);
    // The solver refuses floor, min and the rest for now, so Equation has no rounding key; Graphing draws them.
    expect(find(equationFunctions, '⌊x⌋')).toBeUndefined();
    expect(hiddenLabels(find(phoneFunctionRows(undefined, set(GRAPH_PHONE_EXTRAS)), '⌊x⌋'))).toEqual(['⌈x⌉', 'min', 'max', 'sgn']);
    // A field with no extras has plain keys.
    expect(hiddenLabels(find(phoneFunctionRows(undefined), 'sin'))).toEqual([]);
    expect(find(phoneFunctionRows(undefined), 'sin')?.label).toBe('sin');
  });

  it("packs Equation's functions and operators onto one page, with nothing the first page already has", () => {
    const rows = phoneFunctionRows(newEquationKeyboardLayouts(), set(EQUATION_PHONE_EXTRAS));
    expect(labels(rows)).toEqual([
      ['sin', 'cos', 'tan', 'log₁₀', 'logₐ', 'ln', 'd/dx', 'd/dx|'],
      ['∫', '∫ab', 'lim', '∑', '∏', '!', 'nCr', 'nPr'],
      ['≠', '≤', '≥', 'ⁿ√', 'xₙ', 'x³', '( )ⁿ', 'x⁻¹'],
      ['[ ]', '{ }', '∧', '∨', '¬', '∀', '∃'],
      ['123', '[left]', '[right]', '[backspace]', '[return]'],
    ]);
    for (const row of rows) expect(across(row)).toBeLessThanOrEqual(PHONE_KEYS_ACROSS);
    const first = new Set(phoneKeyRows().flat().map(plainLabel));
    for (const label of labels(rows.slice(0, -1)).flat()) expect(first.has(label), label).toBe(false);
  });

  it("never has a row wider than the screen, for any mode's pages or none", () => {
    const sources: (readonly VirtualKeyboardLayout[] | undefined)[] = [undefined, newEquationKeyboardLayouts(),
      ...(['calculate', 'equation', 'table', 'trigonometry', 'matrix', 'vector', 'geometry'] as const)
        .map((mode) => buildVirtualKeyboardLayouts(createKeyboardContext(mode)))];
    for (const source of sources) {
      for (const extras of [[], EQUATION_PHONE_EXTRAS, GRAPH_PHONE_EXTRAS] as const) {
        const rows = phoneFunctionRows(source, set(extras));
        for (const row of rows) expect(across(row)).toBeLessThanOrEqual(PHONE_KEYS_ACROSS);
        // Left, right, backspace and Enter end every function page.
        expect(labels(rows).at(-1)?.slice(-4)).toEqual(['[left]', '[right]', '[backspace]', '[return]']);
        const all = labels(rows).flat();
        expect(new Set(all).size).toBe(all.length);
      }
    }
    for (const row of phoneLetterRows()) expect(across(row)).toBeLessThanOrEqual(10);
    expect(phoneLetterRows().flat().filter((key) => typeof key === 'object' && key.latex).map(plainLabel).sort().join('')).toBe('abcdefghijklmnopqrstuvwxyz');
  });

  it("shows four tabs: 123, f(x), abc and the field's Greek page, in place of its Core and Letters pages", () => {
    const source = newEquationKeyboardLayouts();
    const pages = phoneKeyboardLayouts(source, EQUATION_PHONE_EXTRAS);
    expect(pages.map((page) => typeof page === 'object' ? page.label : page)).toEqual(['123', 'f(x)', 'abc', 'αβγ']);
    const layerIds = pages.slice(0, 3).map((page) => typeof page === 'object' ? (page.layers?.[0] as { id?: string } | undefined)?.id : undefined);
    expect(layerIds).toEqual([PHONE_KEYS_LAYER, PHONE_FUNCTIONS_LAYER, PHONE_LETTERS_LAYER]);
    // The same pages and extras give the same array, so focusing a field does not rebuild the keyboard.
    expect(phoneKeyboardLayouts(source, EQUATION_PHONE_EXTRAS)).toBe(pages);
    expect(phoneKeyboardLayouts(source, GRAPH_PHONE_EXTRAS)).not.toBe(pages);
    // A field with no pages of its own gets the shared ones, and no Greek tab.
    const shared = phoneKeyboardLayouts(undefined);
    expect(shared.map((page) => typeof page === 'object' ? page.label : page)).toEqual(['123', 'f(x)', 'abc']);
    expect(phoneKeyboardLayouts(undefined)).toBe(shared);
  });

  it('a key label read as text holds no markup, however the markup is nested, and keeps a lone < or >', () => {
    expect(plainLabel({ label: '<span class="a">x</span><span class="rz-more" aria-hidden="true">y</span>' })).toBe('x');
    for (const nested of ['<scr<b>ipt>x', '<<i>b>x', '<<span class="rz-more">y</span>b>x', '<a<b<c>>>x']) {
      expect(plainLabel({ label: nested }), nested).not.toMatch(/<[^>]*>/u);
    }
    expect(plainLabel({ label: '<' })).toBe('<');
    expect(plainLabel({ label: '>' })).toBe('>');
    expect(plainLabel('\\le')).toBe('\\le');
  });
});
