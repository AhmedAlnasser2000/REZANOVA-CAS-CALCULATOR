// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { CapabilityId, GuideArticleId, GuideRoute } from '../../types/calculator';
import { getActiveGuideSymbols } from './symbols';

// The Guide's Symbols page (APP-FRAME1): the symbols by what they are used for, each with its meaning and what a person
// types for it. The typed words were tried in Equation's rows; e2e/guide-symbols.spec.ts tries them again. Where a key
// is comes from the keyboard itself (src/app/workspaces/guide/GuideSymbols.tsx).

export type GuideSymbolRow = {
  id: string;
  /** The keys that insert it, as the keyboard labels them. */
  keys: readonly string[];
  latex?: string;
  meaning: string;
  /** What to type; without it only the key gives the symbol. */
  typed?: string;
  route: GuideRoute;
};
export type GuideSymbolGroup = { id: string; title: string; rows: readonly GuideSymbolRow[] };
type Row = { keys: string | readonly string[]; latex: string; meaning: string; typed?: string; also?: string };

const GROUPS: ReadonlyArray<{ id: string; title: string; rows: readonly Row[] }> = [
  { id: 'numbers', title: 'Numbers and operations', rows: [
    { keys: '+', latex: '+', meaning: 'Plus', typed: '+', also: 'add' },
    { keys: '−', latex: '-', meaning: 'Minus', typed: '-', also: 'subtract negative' },
    { keys: '×', latex: '\\times', meaning: 'Times', typed: 'xx', also: 'multiply' },
    { keys: '÷', latex: '\\div', meaning: 'Divided by', also: 'division' },
    { keys: 'a/b', latex: '\\frac{a}{b}', meaning: 'Fraction', typed: 'a/b', also: 'divide' },
    { keys: 'xⁿ', latex: 'x^{n}', meaning: 'Power', typed: 'x^n', also: 'exponent' },
    { keys: 'x²', latex: 'x^{2}', meaning: 'Square', typed: 'x^2' },
    { keys: 'x³', latex: 'x^{3}', meaning: 'Cube', typed: 'x^3' },
    { keys: 'x⁻¹', latex: 'x^{-1}', meaning: 'One divided by x', typed: 'x^-1', also: 'reciprocal inverse' },
    { keys: '( )ⁿ', latex: '(x)^{n}', meaning: 'Power of a group', typed: '(x)^n' },
    { keys: '√', latex: '\\sqrt{x}', meaning: 'Square root', typed: 'sqrt' },
    { keys: 'ⁿ√', latex: '\\sqrt[n]{x}', meaning: 'Root of any degree', also: 'nth cube' },
    { keys: '|x|', latex: '\\left|x\\right|', meaning: 'Absolute value', typed: 'abs' },
    { keys: 'π', latex: '\\pi', meaning: 'The number π', typed: 'pi' },
    { keys: 'e', latex: 'e', meaning: 'The number e', typed: 'e' },
    { keys: 'xₙ', latex: 'x_{n}', meaning: 'Lower index', typed: 'x_n', also: 'subscript' },
    { keys: ['(', ')'], latex: '(\\;\\;)', meaning: 'Parentheses', typed: '( )', also: 'brackets' },
    { keys: '[ ]', latex: '[\\;\\;]', meaning: 'Square brackets', typed: '[ ]' },
    { keys: '{ }', latex: '\\{\\;\\;\\}', meaning: 'Braces', typed: '{ }', also: 'curly brackets' },
    { keys: [...'0123456789'], latex: '0\\ldots 9', meaning: 'Digits', typed: '0 … 9', also: 'numbers' },
    { keys: '.', latex: '0.5', meaning: 'Decimal point', typed: '.' },
    { keys: ',', latex: ',', meaning: 'Comma, between parts', typed: ',', also: 'separator' },
    { keys: ['x', 'y', 'a', 'b', 'c', 'n'], latex: 'x', meaning: 'Letters', typed: 'x', also: 'variable unknown' },
    { keys: 'Ans', latex: '\\mathrm{Ans}', meaning: 'Previous answer', typed: 'Ans' },
  ] },
  { id: 'comparing', title: 'Comparing', rows: [
    { keys: '=', latex: '=', meaning: 'Equals', typed: '=' },
    { keys: '≠', latex: '\\ne', meaning: 'Not equal', typed: '!=' },
    { keys: '<', latex: '<', meaning: 'Less than', typed: '<' },
    { keys: '>', latex: '>', meaning: 'Greater than', typed: '>' },
    { keys: '≤', latex: '\\le', meaning: 'Less than or equal', typed: '<=' },
    { keys: '≥', latex: '\\ge', meaning: 'Greater than or equal', typed: '>=' },
  ] },
  { id: 'logic', title: 'Logic', rows: [
    { keys: '∧', latex: '\\land', meaning: 'And: both conditions hold', typed: 'and' },
    { keys: '∨', latex: '\\lor', meaning: 'Or: at least one holds', typed: 'or' },
    { keys: '¬', latex: '\\neg', meaning: 'Not: turns a condition round', typed: 'not', also: 'negation' },
    { keys: '∀', latex: '\\forall', meaning: 'For all real values', typed: 'forall' },
    { keys: '∃', latex: '\\exists', meaning: 'There is at least one real value', typed: 'exists' },
  ] },
  { id: 'calculus', title: 'Calculus', rows: [
    { keys: '∫', latex: '\\textstyle\\int f\\,dx', meaning: 'Integral', typed: 'int', also: 'indefinite' },
    { keys: '∫ab', latex: '\\textstyle\\int_{a}^{b}f\\,dx', meaning: 'Integral from a to b', also: 'definite' },
    { keys: 'd/dx', latex: '\\frac{d}{dx}', meaning: 'Derivative by x', also: 'differentiate' },
    { keys: 'd/dx|', latex: '\\left.\\frac{df}{dx}\\right|_{x=a}', meaning: 'Derivative at a point', also: 'differentiate' },
    { keys: 'lim', latex: '\\lim_{x\\to a}', meaning: 'Limit', typed: 'lim' },
  ] },
  { id: 'functions', title: 'Functions', rows: [
    { keys: 'sin', latex: '\\sin x', meaning: 'Sine', typed: 'sin' },
    { keys: 'cos', latex: '\\cos x', meaning: 'Cosine', typed: 'cos' },
    { keys: 'tan', latex: '\\tan x', meaning: 'Tangent', typed: 'tan' },
    { keys: 'ln', latex: '\\ln x', meaning: 'Natural logarithm', typed: 'ln' },
    { keys: 'log', latex: '\\log x', meaning: 'Logarithm; in Equation also the natural one', typed: 'log' },
    { keys: 'log₁₀', latex: '\\log_{10}x', meaning: 'Logarithm to base 10', typed: 'log_10' },
    { keys: 'logₐ', latex: '\\log_{a}x', meaning: 'Logarithm to base a', typed: 'log_a' },
  ] },
  { id: 'counting', title: 'Sums and counting', rows: [
    { keys: '∑', latex: '\\textstyle\\sum_{k=1}^{n}', meaning: 'Sum', typed: 'sum', also: 'sigma summation' },
    { keys: '∏', latex: '\\textstyle\\prod_{k=1}^{n}', meaning: 'Product', typed: 'prod' },
    { keys: '!', latex: 'n!', meaning: 'Factorial of a whole number', typed: 'n!' },
    { keys: 'nCr', latex: '\\mathrm{nCr}', meaning: 'Choices where order does not matter', also: 'combinations' },
    { keys: 'nPr', latex: '\\mathrm{nPr}', meaning: 'Choices where order matters', also: 'permutations' },
  ] },
  { id: 'greek', title: 'Greek letters', rows: [
    ...([['α', 'Alpha'], ['β', 'Beta'], ['γ', 'Gamma'], ['ε', 'Epsilon', 'varepsilon'], ['θ', 'Theta'], ['λ', 'Lambda'], ['μ', 'Mu'], ['ρ', 'Rho'], ['φ', 'Phi']] as const)
      .map(([keys, meaning, typed = meaning.toLowerCase()]) => ({ keys, latex: `\\${typed}`, meaning, typed })),
    { keys: 'Σ', latex: '\\Sigma', meaning: 'Capital sigma, a letter and not a sum', typed: 'Sigma' },
  ] },
];

/** The keyboard pages that belong only to workspaces being rebuilt. */
const REBUILT_PAGES = new Set(['trig', 'angles', 'geometry', 'coordinate', 'matrixVec']);
export const REBUILT_SYMBOLS = 'rebuilt';

const normalize = (text: string) => text.normalize('NFKC').toLowerCase().replaceAll('−', '-')
  .replaceAll('≤', '<=').replaceAll('≥', '>=').replaceAll('≠', '!=').replace(/\s+/gu, ' ').trim();
const escaped = (text: string) => text.replace(/[.*+?^${}()|[\]\\]/gu, '\\$&');

/** A word is found where a word starts, so "int" finds the integral and not "point"; a sign is found anywhere. */
function finds(query: string) {
  const key = normalize(query); const word = /^[a-z]/u.test(key); const starts = new RegExp(`(?:^|[^a-z])${escaped(key)}`, 'u');
  return (text: string) => (word ? starts.test(normalize(text)) : normalize(text).includes(key));
}

/** Every symbol the enabled keyboards can insert, in its group; those of workspaces being rebuilt come last. */
export function guideSymbolGroups(capabilities: readonly CapabilityId[], query = ''): GuideSymbolGroup[] {
  const symbols = getActiveGuideSymbols(capabilities); const found = finds(query); const all = query.trim() === '';
  const current = new Map(symbols.filter((symbol) => !REBUILT_PAGES.has(symbol.keyboardPageId ?? '')).map((symbol) => [symbol.label, symbol]));
  const article = (id: GuideArticleId | undefined): GuideRoute => ({ screen: 'article', articleId: id ?? 'notation' });
  const groups: GuideSymbolGroup[] = GROUPS.map(({ id, title, rows }) => ({ id, title, rows: rows.flatMap(({ keys, latex, meaning, typed, also = '' }) => {
    const labels = typeof keys === 'string' ? [keys] : keys; const symbol = labels.map((label) => current.get(label)).find((entry) => entry !== undefined);
    if (!all && ![title, meaning, typed ?? '', also, latex, ...labels].some(found)) return [];
    return [{ id: symbol?.id ?? `symbol-${labels[0]}`, keys: labels, latex, meaning, typed, route: article(symbol?.articleIds[0]) }];
  }) }));
  groups.push({ id: REBUILT_SYMBOLS, title: 'Symbols of workspaces being rebuilt', rows: symbols
    .filter((symbol) => REBUILT_PAGES.has(symbol.keyboardPageId ?? '') && (all || [symbol.label, symbol.meaning].some(found)))
    .map((symbol) => ({ id: symbol.id, keys: [symbol.label], meaning: symbol.meaning, route: article(symbol.articleIds[0]) })) });
  return groups.filter((group) => group.rows.length > 0);
}
