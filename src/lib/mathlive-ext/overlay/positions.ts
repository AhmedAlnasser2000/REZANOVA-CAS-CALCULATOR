// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// From the binder's ranges to MathLive's atoms (W0A-5 MATHLIVE1 part 5b). The binder reports positions as UTF-16
// ranges of the row's LaTeX (contract version 1), which is the field's `getValue()`. MathLive's public API gives, for
// each caret offset, the atom before it: its LaTeX, its depth and its screen box (`getElementInfo`). Atoms come in
// document order, a structure's children before the structure itself.
//
// The map matches each leaf atom (one symbol: `x`, `2`, `\sin`, or a styled letter such as `\mathit{m}`) to the next
// symbol token of the row's LaTeX, skipping the tokens that are structure (`\frac`, braces, `^`, `\left(`) and the
// arguments that are not mathematics (`\htmlData`'s attributes). A structure (a fraction, a bracket group) covers
// its children's range. A self-check confirms that every leaf matched the text at its range.

/** One LaTeX token and its UTF-16 range in the row's LaTeX. */
export interface Token { readonly text: string; readonly start: number; readonly end: number }

/** Commands whose first braced argument is not mathematics: its tokens are skipped. */
const TEXT_ARGUMENT = new Set(['\\htmlData', '\\htmlId', '\\cssId', '\\class', '\\htmlStyle', '\\begin', '\\end', '\\color', '\\textcolor', '\\colorbox', '\\href']);
/** Commands that only shape what follows, never a symbol of their own. */
const STRUCTURE = new Set([
  '\\frac', '\\dfrac', '\\tfrac', '\\cfrac', '\\sqrt', '\\left', '\\right', '\\middle', '\\mathit', '\\mathrm', '\\mathbf', '\\mathsf',
  '\\mathtt', '\\mathcal', '\\mathbb', '\\mathfrak', '\\boldsymbol', '\\text', '\\textrm', '\\textit', '\\textbf', '\\operatorname',
  '\\binom', '\\overline', '\\underline', '\\hat', '\\bar', '\\vec', '\\dot', '\\ddot', '\\tilde', '\\widehat', '\\widetilde',
  '\\displaystyle', '\\textstyle', '\\limits', '\\nolimits', ...TEXT_ARGUMENT,
]);
const STYLE_WRAPPER = /^\\(?:mathit|mathrm|mathbf|mathsf|mathtt|mathcal|mathbb|mathfrak|boldsymbol|text|textrm|textit|textbf)\{(.+)\}$/s;

/** The row's LaTeX as tokens: commands (`\frac`, `\,`), single characters; whitespace dropped. */
export function tokenize(latex: string): Token[] {
  const out: Token[] = [];
  for (let i = 0; i < latex.length;) {
    const c = latex[i];
    if (c === ' ' || c === '\n' || c === '\t') { i += 1; continue; }
    if (c === '\\') {
      const m = /^\\(?:[A-Za-z]+|.)/s.exec(latex.slice(i));
      const text = m ? m[0] : '\\';
      out.push({ text, start: i, end: i + text.length });
      i += text.length;
      continue;
    }
    const cp = latex.codePointAt(i) ?? 0;
    const len = cp > 0xffff ? 2 : 1;
    out.push({ text: latex.slice(i, i + len), start: i, end: i + len });
    i += len;
  }
  return out;
}

/** The symbol tokens: everything but structure, braces, scripts and the delimiters of `\left`/`\right`. */
export function symbolTokens(tokens: readonly Token[]): Token[] {
  const out: Token[] = [];
  for (let k = 0; k < tokens.length; k++) {
    const t = tokens[k];
    if (TEXT_ARGUMENT.has(t.text) && tokens[k + 1]?.text === '{') {
      // Skip the braced argument that is not mathematics.
      let depth = 0;
      for (k += 1; k < tokens.length; k++) {
        if (tokens[k].text === '{') depth += 1;
        else if (tokens[k].text === '}' && --depth === 0) break;
      }
      continue;
    }
    if (t.text === '\\left' || t.text === '\\right' || t.text === '\\middle') { k += 1; continue; }
    if (STRUCTURE.has(t.text) || t.text === '{' || t.text === '}' || t.text === '^' || t.text === '_') continue;
    out.push(t);
  }
  return out;
}

/** What MathLive reports for one caret offset (the atom before it). */
export interface AtomInfo { readonly depth?: number; readonly latex?: string; readonly bounds?: { left: number; top: number; right: number; bottom: number } }

/** An atom placed in the row's LaTeX: the caret offset after it, its range, and whether it is a leaf. */
export interface PlacedAtom { readonly offset: number; readonly depth: number; readonly start: number; readonly end: number; readonly leaf: boolean }

/** A leaf atom's symbol: its LaTeX without a style wrapper, when that is one token. */
function leafSymbol(latex: string): string | undefined {
  const inner = STYLE_WRAPPER.exec(latex)?.[1] ?? latex;
  const tokens = tokenize(inner);
  return tokens.length === 1 && !STRUCTURE.has(tokens[0].text) && !'{}^_'.includes(tokens[0].text) ? tokens[0].text : undefined;
}

/**
 * Places every atom (caret offsets 1..last) in the row's LaTeX. Leaves are matched in order to symbol tokens;
 * a structure spans its descendants (the offsets just before it, deeper than it). Returns undefined when the atoms
 * do not match the LaTeX (the self-check), so a caller never draws a mark in the wrong place.
 */
export function placeAtoms(latex: string, infos: readonly (AtomInfo | undefined)[]): PlacedAtom[] | undefined {
  const symbols = symbolTokens(tokenize(latex));
  const placed: PlacedAtom[] = [];
  let next = 0;
  for (let offset = 1; offset < infos.length; offset++) {
    const info = infos[offset];
    const text = info?.latex ?? '';
    const depth = info?.depth ?? 0;
    if (text === '') continue;
    const symbol = leafSymbol(text);
    if (symbol !== undefined) {
      while (next < symbols.length && symbols[next].text !== symbol) next += 1;
      if (next === symbols.length) return undefined;
      placed.push({ offset, depth, start: symbols[next].start, end: symbols[next].end, leaf: true });
      next += 1;
      continue;
    }
    // A structure: its descendants are the placed atoms just before it that are deeper.
    let first = placed.length;
    while (first > 0 && placed[first - 1].depth > depth) first -= 1;
    const children = placed.slice(first);
    if (children.length === 0) continue; // an empty structure has nothing to mark
    placed.push({ offset, depth, start: Math.min(...children.map(c => c.start)), end: Math.max(...children.map(c => c.end)), leaf: false });
  }
  return placed;
}

/** A screen rectangle. */
export interface Rect { readonly left: number; readonly top: number; readonly right: number; readonly bottom: number }

/**
 * The screen boxes of a LaTeX range: every leaf inside it, plus each structure whose whole content is inside it
 * (so a fraction's bar and a bracket's delimiters are covered). Empty when nothing visible lies in the range.
 */
export function boxesOfRange(placed: readonly PlacedAtom[], infos: readonly (AtomInfo | undefined)[], start: number, end: number): Rect[] {
  const inside = (a: PlacedAtom) => a.start >= start && a.end <= end && a.end > a.start;
  const boxes: Rect[] = [];
  for (const a of placed) {
    const b = infos[a.offset]?.bounds;
    if (!b || !inside(a) || b.right <= b.left) continue;
    boxes.push({ left: b.left, top: b.top, right: b.right, bottom: b.bottom });
  }
  return boxes;
}

/** One rectangle around boxes (a mark is drawn under it). */
export function union(boxes: readonly Rect[]): Rect | undefined {
  if (boxes.length === 0) return undefined;
  return {
    left: Math.min(...boxes.map(b => b.left)), top: Math.min(...boxes.map(b => b.top)),
    right: Math.max(...boxes.map(b => b.right)), bottom: Math.max(...boxes.map(b => b.bottom)),
  };
}

/** The atom under a caret offset's left side: its LaTeX range, for a click (the meaning menu). */
export function rangeAtOffset(placed: readonly PlacedAtom[], offset: number): { start: number; end: number } | undefined {
  const a = placed.find(p => p.offset === offset && p.leaf);
  return a ? { start: a.start, end: a.end } : undefined;
}
