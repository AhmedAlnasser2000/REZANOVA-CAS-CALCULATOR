// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// Meanings stored inside tokens (W0A-5 MATHLIVE1 part 5a; math input language spec §15): a letter with a chosen
// meaning is `\htmlData{sym=<meaning id>}{<glyph>}` in the row's LaTeX, which the binder reads (W0A-4 INPUT1). The
// tokens themselves are written by applying the binder's switch edits to the row; this module keeps them whole while
// the user edits, through MathLive's public API only.
//
// MathLive gives a token two caret positions inside it (before and after its glyph) besides the two outside it. A
// letter typed at the inner position after the glyph goes into the token, and Backspace there leaves an empty
// `\htmlData{…}{}` (checked on MathLive 0.111.4). So the caret is never left inside a token: moving right into one
// jumps past it, moving left jumps before it, and a click (or a move made in code) goes to the nearer edge. From outside, typing
// stays outside and Backspace removes the whole token, as for any other symbol.
import type { MathfieldElement } from 'mathlive';

/** A meaning id as the registry writes it (`elementary-charge`, `bessel-j`). */
const MEANING_ID = /^[a-z][a-z0-9-]*$/;
const TOKEN_START = '\\htmlData{sym=';

/** The LaTeX of a meaning token (what a switch's edit writes). */
export function meaningToken(id: string, glyph: string): string {
  if (!MEANING_ID.test(id)) throw new Error(`not a meaning id: ${id}`);
  return `${TOKEN_START}${id}}{${glyph}}`;
}

/** A token's caret offsets: `before` and `end` lie outside it; the offsets strictly between lie inside. */
export interface TokenSpan { readonly id: string; readonly before: number; readonly end: number }

type Field = Pick<MathfieldElement, 'lastOffset' | 'getElementInfo'>;

/**
 * The meaning tokens of a field, from each caret offset's element info: an offset inside a token carries its
 * `data.sym`, and the offset just after it is the token itself (its LaTeX is the whole `\htmlData…`).
 */
export function tokenSpans(field: Field): TokenSpan[] {
  const spans: TokenSpan[] = [];
  let first: number | undefined;
  for (let k = 0; k <= field.lastOffset; k++) {
    const info = field.getElementInfo(k);
    const id = info?.data?.sym;
    if (id === undefined) { first = undefined; continue; }
    first ??= k;
    if ((info?.latex ?? '').startsWith(TOKEN_START)) {
      spans.push({ id, before: first - 1, end: k });
      first = undefined;
    }
  }
  return spans;
}

/** The meaning stored at a caret offset (inside a token, or just after it), if any. */
export function meaningAt(field: Pick<MathfieldElement, 'getElementInfo'>, offset: number): string | undefined {
  return field.getElementInfo(offset)?.data?.sym;
}

/** The way an arrow key moved the caret, or undefined for a click or a move made in code. */
export type CaretDirection = 'left' | 'right' | undefined;

/**
 * Where a collapsed caret at `next` should be, so it is never inside a token: past the token after an arrow to the
 * right, before it after an arrow to the left, and otherwise (a click, a move in code) the nearer edge.
 */
export function caretOutside(spans: readonly TokenSpan[], next: number, direction: CaretDirection): number {
  const span = spans.find(s => next > s.before && next < s.end);
  if (!span) return next;
  if (direction === 'right') return span.end;
  if (direction === 'left') return span.before;
  return next - span.before <= span.end - next ? span.before : span.end;
}

/**
 * Keeps a field's caret outside meaning tokens; returns the function that stops it. The direction comes from the
 * last arrow key (a position remembered between events would go stale: `setValue` moves the caret silently).
 */
export function keepCaretOutsideTokens(field: MathfieldElement): () => void {
  let direction: CaretDirection;
  let moving = false;
  const onKey = (event: KeyboardEvent) => {
    direction = event.key === 'ArrowRight' ? 'right' : event.key === 'ArrowLeft' ? 'left' : undefined;
  };
  const onSelection = () => {
    if (moving) return;
    const way = direction;
    direction = undefined;
    const [range] = field.selection.ranges;
    if (field.selection.ranges.length !== 1 || range[0] !== range[1]) return;
    const target = caretOutside(tokenSpans(field), field.position, way);
    if (target === field.position) return;
    moving = true;
    try { field.position = target; } finally { moving = false; }
  };
  field.addEventListener('keydown', onKey, { capture: true });
  field.addEventListener('selection-change', onSelection);
  return () => {
    field.removeEventListener('keydown', onKey, { capture: true });
    field.removeEventListener('selection-change', onSelection);
  };
}
