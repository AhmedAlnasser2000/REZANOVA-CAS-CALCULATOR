// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/**
 * The phone keyboard (OFFLINE1 decisions 21–25, docs/architecture/app-shell/offline1-spec.md §13). Four pages, all
 * of whose tabs fit on a phone's screen:
 * - `123`: a whole equation on one page, 8 keys across and 5 rows;
 * - `f(x)`: every function and operator of the field's own pages, packed 8 across, in place of seven small tabs;
 * - `abc`: all the letters;
 * - `αβγ`: the field's Greek page, if it has one.
 *
 * More sits behind a long press (MathLive's variants panel: hold, slide, lift). A key that hides more shows its first
 * hidden symbol in its corner. A workspace gets only the extra names it reads (`PhoneExtra`), as tested on the real
 * pages on 2026-12-19 (spec §13).
 *
 * Built only from MathLive's documented layout options (layers with an id, keycap labels, variants, widths, shortcuts
 * and the `switchKeyboardLayer` command); the sizes are in src/styles/app/phone.css, which finds a layer by its id.
 * A layer `container` is not used: MathLive makes the whole keyboard's background transparent for one.
 */
// MathLive's types are not imported here (the freeze's importer list only shrinks, src/lib/mathlive-freeze.test.ts):
// these are the parts of its documented keycap and layout shapes this module reads and writes. `MathEditor` hands the
// result to MathLive.
/** A keycap, as MathLive's `layouts` setting takes one. */
export interface PhoneKeycap {
  label?: string;
  insert?: string;
  latex?: string;
  key?: string;
  command?: string | readonly unknown[];
  class?: string;
  width?: 0.5 | 1 | 1.5 | 2 | 5;
  variants?: string | readonly (string | PhoneKeycap)[];
  shift?: string | PhoneKeycap;
  tooltip?: string;
}
type Key = string | PhoneKeycap;
/** A page of keys: one a field brings (its `rows`), or one of ours (a layer with an id). */
interface PhoneKeyboardPage {
  id?: string;
  label?: string;
  tooltip?: string;
  displayEditToolbar?: boolean;
  rows?: readonly (readonly Key[])[];
  layers?: readonly unknown[];
}
type Page = string | PhoneKeyboardPage;
type Width = NonNullable<PhoneKeycap['width']>;

export const PHONE_KEYS_LAYER = 'rezanova-phone-keys';
export const PHONE_FUNCTIONS_LAYER = 'rezanova-phone-functions';
export const PHONE_LETTERS_LAYER = 'rezanova-phone-letters';
export const PHONE_KEYS_ACROSS = 8;

/**
 * Names a workspace reads beyond the shared pages' keys:
 * - `inverse-trig`, `hyperbolic`, `reciprocal-trig`: behind sin, cos and tan;
 * - `exp`: eˣ behind ln;
 * - `dot`: · behind ×; `imaginary`: i behind e; `degree`: ° behind π;
 * - `rounding`: a ⌊x⌋ key with ⌈x⌉, min, max and sgn behind it.
 */
export type PhoneExtra = 'inverse-trig' | 'hyperbolic' | 'reciprocal-trig' | 'exp' | 'dot' | 'imaginary' | 'degree' | 'rounding';

/** The pages the phone keyboard replaces: everything on them is on the `123` and `abc` pages. */
const REPLACED_PAGES: readonly string[] = ['core', 'letters'];
const GREEK_PAGE = 'greek';
/** The order of a field's pages on the `f(x)` page: functions first; pages not named here follow in their own order. */
const PAGE_ORDER: readonly string[] = ['functions', 'trig', 'calculus', 'discrete', 'combinatorics', 'relations', 'algebra'];

const insert = (label: string, latex: string, more: PhoneKeycap = {}): PhoneKeycap => ({
  label, insert: latex, class: label.length > 2 ? 'small' : undefined, ...more,
});
const digit = (value: string): Key => insert(value, value);
const switchTo = (label: string, layer: string, width?: Width): Key => ({
  label, command: ['switchKeyboardLayer', layer], class: 'action small', ...(width ? { width } : {}),
});
// The space a real keyboard types in a maths field (`MathEditor` inserts `\quad` for Space), so a keyword and a space
// starts a declaration row from this key too.
const space = (width: Width): Key => ({ label: 'space', insert: '\\quad', class: 'action small', width });

/** A key's label as text: without its corner mark and without markup. */
export function plainLabel(key: Key): string {
  let text = typeof key === 'string' ? key : (key.label ?? key.latex ?? '');
  // Repeated until nothing changes, so that taking one piece of markup out can never leave another behind.
  for (let before = ''; before !== text;) {
    before = text;
    text = text.replace(/<span class="rz-more"[^>]*>[^<]*<\/span>/gu, '').replace(/<[^>]*>/gu, '');
  }
  return text;
}

/** The corner mark of a key that hides more: its first hidden symbol (decision 25). */
export function withCornerMark(key: PhoneKeycap): PhoneKeycap {
  const variants = Array.isArray(key.variants) ? key.variants : [];
  const first = variants[0];
  if (first === undefined || !key.label || key.label.includes('rz-more')) return key;
  return { ...key, label: `${key.label}<span class="rz-more" aria-hidden="true">${plainLabel(first)}</span>` };
}

// `#0` is the selection, or an empty place. Not `#@`, which also takes what stands before the caret: a second function
// key put everything already in the brackets inside itself (owner's report, 2026-12-30).
const fn = (label: string, name: string): PhoneKeycap => insert(label, `${name}\\left(#0\\right)`);

/** What sits behind a key, by the key's label, for the extras a workspace reads. */
function hidden(label: string, extras: ReadonlySet<PhoneExtra>): Key[] {
  const trio = (inverse: Key, hyperbolic: Key, reciprocal: Key): Key[] => [
    ...(extras.has('inverse-trig') ? [inverse] : []),
    ...(extras.has('hyperbolic') ? [hyperbolic] : []),
    ...(extras.has('reciprocal-trig') ? [reciprocal] : []),
  ];
  switch (label) {
    case 'sin': return trio(fn('sin⁻¹', '\\arcsin'), fn('sinh', '\\sinh'), fn('csc', '\\csc'));
    case 'cos': return trio(fn('cos⁻¹', '\\arccos'), fn('cosh', '\\cosh'), fn('sec', '\\sec'));
    case 'tan': return trio(fn('tan⁻¹', '\\arctan'), fn('tanh', '\\tanh'), fn('cot', '\\cot'));
    case 'ln': return extras.has('exp') ? [insert('eˣ', '\\exponentialE^{#0}')] : [];
    case '×': return extras.has('dot') ? [insert('·', '\\cdot')] : [];
    case 'e': return extras.has('imaginary') ? [insert('i', '\\imaginaryI')] : [];
    case 'π': return extras.has('degree') ? [insert('°', '\\degree')] : [];
    default: return [];
  }
}

const withHidden = (key: PhoneKeycap, extras: ReadonlySet<PhoneExtra>): PhoneKeycap => {
  const more = hidden(plainLabel(key), extras);
  const own = Array.isArray(key.variants) ? key.variants : [];
  return withCornerMark(more.length > 0 ? { ...key, variants: [...own, ...more] } : key);
};

/** The `123` page: 8 across, 5 rows. */
export function phoneKeyRows(extras: ReadonlySet<PhoneExtra> = new Set()): Key[][] {
  const key = (label: string, latex: string, variants: Key[] = []) => withHidden(insert(label, latex, variants.length > 0 ? { variants } : {}), extras);
  return [
    [
      key('x', 'x', ['a', 'b', 'c', 'n', 't']),
      key('y', 'y', ['z']),
      key('(', '('),
      key(')', ')'),
      key('=', '=', [insert('≠', '\\ne')]),
      key('<', '<', [insert('≤', '\\le')]),
      key('>', '>', [insert('≥', '\\ge')]),
      { label: '[backspace]', width: 1 },
    ],
    [
      digit('7'), digit('8'), digit('9'),
      key('÷', '\\div'),
      key('a/b', '\\frac{#@}{#?}'),
      key('xⁿ', '^{#0}'),
      key('x²', '^{2}'),
      key('√', '\\sqrt{#0}', [insert('ⁿ√', '\\sqrt[#0]{#?}')]),
    ],
    [
      digit('4'), digit('5'), digit('6'),
      key('×', '\\times'),
      key('π', '\\pi'),
      key('e', '\\exponentialE'),
      key('|x|', '\\left|#0\\right|'),
      key(',', ','),
    ],
    [
      digit('1'), digit('2'), digit('3'),
      key('−', '-'),
      '[left]',
      '[right]',
      { label: '[return]', width: 2 },
    ],
    [
      digit('0'),
      key('.', '.'),
      key('Ans', 'Ans'),
      key('+', '+'),
      space(2),
      key('∞', '\\infty'),
      switchTo('abc', PHONE_LETTERS_LAYER),
    ],
  ];
}

/** The labels a finger reaches directly on the `123` page; the `f(x)` page does not repeat them. */
const ON_KEYS_PAGE: ReadonlySet<string> = new Set([...phoneKeyRows().flat().map(plainLabel), '( )']);

/** The functions and operators of a field that brings no pages of its own (Integration, Graphing). */
const SHARED_FUNCTION_KEYS: readonly PhoneKeycap[] = [
  fn('sin', '\\sin'), fn('cos', '\\cos'), fn('tan', '\\tan'), fn('ln', '\\ln'), fn('log', '\\log'),
  insert('logₐ', '\\log_{#0}\\left(#?\\right)'),
  insert('∫', '\\int #0\\, dx'), insert('d/dx', '\\frac{d}{dx}#0'),
  insert('∑', '\\sum_{#0=#?}^{#?}{#?}'), insert('∏', '\\prod_{#0=#?}^{#?}{#?}'), insert('!', '!'),
  insert('≠', '\\ne'), insert('≤', '\\le'), insert('≥', '\\ge'),
  insert('xₙ', '_{#0}'), insert('x³', '^{3}'), insert('x⁻¹', '^{-1}'),
  insert('[ ]', '\\left[#0\\right]'), insert('{ }', '\\left\\{#0\\right\\}'),
];

const isInsertKey = (key: Key): key is PhoneKeycap =>
  typeof key === 'object' && key.command === undefined && Boolean(key.label) && Boolean(key.insert ?? key.latex);

function pageRank(layout: Page, position: number): number {
  const rank = typeof layout === 'object' && layout.id ? PAGE_ORDER.indexOf(layout.id) : -1;
  return rank >= 0 ? rank : PAGE_ORDER.length + position;
}

/** A field's function and operator keys in `f(x)` order: none that the `123` page has, none twice. */
function functionKeys(layouts: readonly Page[] | undefined): PhoneKeycap[] {
  if (!layouts) return [...SHARED_FUNCTION_KEYS];
  const pages = layouts
    .flatMap((layout, position) => (typeof layout === 'object' && Array.isArray(layout.rows)
      && !REPLACED_PAGES.includes(layout.id ?? '') && layout.id !== GREEK_PAGE
      ? [{ rows: layout.rows as readonly (readonly Key[])[], rank: pageRank(layout, position) }] : []))
    .sort((a, b) => a.rank - b.rank);
  const seen = new Set<string>();
  const keys: PhoneKeycap[] = [];
  for (const { rows: pageRows } of pages) {
    for (const key of pageRows.flat()) {
      if (!isInsertKey(key)) continue;
      const label = plainLabel(key);
      if (ON_KEYS_PAGE.has(label) || seen.has(label)) continue;
      seen.add(label);
      keys.push(key);
    }
  }
  return keys;
}

/** The `f(x)` page: the field's keys 8 across, then the moving keys. A short last row joins the moving keys. */
export function phoneFunctionRows(layouts: readonly Page[] | undefined, extras: ReadonlySet<PhoneExtra> = new Set()): Key[][] {
  const keys: Key[] = functionKeys(layouts).map((key) => withHidden(key, extras));
  if (extras.has('rounding')) {
    keys.push(withCornerMark(insert('⌊x⌋', '\\lfloor #0\\rfloor', {
      variants: [insert('⌈x⌉', '\\lceil #0\\rceil'), insert('min', '\\min\\left(#0,#?\\right)'), insert('max', '\\max\\left(#0,#?\\right)'),
        insert('sgn', '\\operatorname{sgn}\\left(#0\\right)')],
    })));
  }
  const rows: Key[][] = [];
  for (let start = 0; start < keys.length; start += PHONE_KEYS_ACROSS) rows.push(keys.slice(start, start + PHONE_KEYS_ACROSS));
  const last = rows.at(-1);
  const spare = last !== undefined && last.length <= 4 ? rows.pop() ?? [] : [];
  // Left, right, backspace and Enter are always there. The 123 key joins them when there is room (the 123 tab is
  // always in view above), and Enter is two keys wide when there is room for that too.
  const room = PHONE_KEYS_ACROSS - spare.length - 4;
  rows.push([...spare, ...(room >= 1 ? [switchTo('123', PHONE_KEYS_LAYER)] : []), '[left]', '[right]', { label: '[backspace]', width: 1 },
    { label: '[return]', width: room >= 2 ? 2 : 1 }]);
  return rows;
}

const letter = (value: string): Key => ({ latex: value, shift: value.toUpperCase() });
const letters = (row: string): Key[] => [...row].map(letter);

export function phoneLetterRows(): Key[][] {
  return [
    letters('qwertyuiop'),
    letters('asdfghjkl'),
    ['[shift]', ...letters('zxcvbnm'), '[backspace]'],
    [switchTo('123', PHONE_KEYS_LAYER, 1.5), insert(',', ','), space(5), insert('.', '.'), { label: '[return]', width: 1.5 }],
  ];
}

const NO_EXTRAS: readonly PhoneExtra[] = [];
const cache = new WeakMap<object, Map<string, readonly Page[]>>();
const NO_PAGES = {};

/**
 * A field's pages as a phone shows them: `123`, `f(x)`, `abc`, then its Greek page. The same pages and extras give
 * the same array, so a field does not rebuild the keyboard each time it takes focus.
 */
export function phoneKeyboardLayouts(
  layouts: readonly Page[] | undefined,
  extras: readonly PhoneExtra[] = NO_EXTRAS,
): readonly Page[] {
  const byExtras = cache.get(layouts ?? NO_PAGES) ?? new Map<string, readonly Page[]>();
  cache.set(layouts ?? NO_PAGES, byExtras);
  const signature = [...extras].sort().join(' ');
  const known = byExtras.get(signature);
  if (known) return known;
  const set = new Set(extras);
  const greek = layouts?.find((layout) => typeof layout === 'object' && layout.id === GREEK_PAGE);
  const result: Page[] = [
    { id: 'phone-keys', label: '123', tooltip: 'Numbers and symbols', displayEditToolbar: true,
      layers: [{ id: PHONE_KEYS_LAYER, rows: phoneKeyRows(set) }] },
    { id: 'phone-functions', label: 'f(x)', tooltip: 'Functions and operators', displayEditToolbar: true,
      layers: [{ id: PHONE_FUNCTIONS_LAYER, rows: phoneFunctionRows(layouts, set) }] },
    { id: 'phone-letters', label: 'abc', tooltip: 'Letters', displayEditToolbar: true,
      layers: [{ id: PHONE_LETTERS_LAYER, rows: phoneLetterRows() }] },
    ...(greek && typeof greek === 'object' ? [{ ...greek, label: 'αβγ' }] : []),
  ];
  byExtras.set(signature, result);
  return result;
}

/**
 * The extra names Graphing draws (each tested on the page on 2026-12-19). Not here because the plotter refuses them:
 * gcd, lcm, ±, ° and i.
 */
export const GRAPH_PHONE_EXTRAS: readonly PhoneExtra[] = ['inverse-trig', 'hyperbolic', 'reciprocal-trig', 'exp', 'dot', 'rounding'];
