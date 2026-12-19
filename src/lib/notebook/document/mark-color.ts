// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/**
 * The colour of a Notebook text mark (highlight or text colour), checked before it reaches CSS, the editor's
 * `style` attribute or a Word file (OFFLINE1 security review, docs/architecture/app-shell/offline1-spec.md §9).
 *
 * A saved or imported document can hold any string there, and every place that draws a mark writes the colour
 * into CSS: the web export's `styles.css`, the editor's inline style, the print view. A string such as
 * `red;} * { background: url(https://example.com/t) }` would end its rule and start others. So only plain
 * colours pass: hex, `rgb()`/`rgba()`/`hsl()`/`hsla()` with numbers only, and colour names (letters only).
 * Anything else is dropped, so the mark keeps its default colour and the document still opens.
 */

// No real colour is longer than this, and the cap bounds the work the patterns below can do on a hostile value.
const MAX_LENGTH = 64;
const HEX = /^#(?:[0-9a-f]{3,4}|[0-9a-f]{6}|[0-9a-f]{8})$/iu;
// Three numbers and an optional alpha, with a separator required between them, so a value has one reading only.
// (An earlier pattern let adjacent digits split into components in many ways: 400 digits took it 7 seconds.)
const NUMBER = String.raw`[+-]?(?:\d{1,10}(?:\.\d{0,10})?|\.\d{1,10})(?:%|deg|grad|rad|turn)?`;
const BETWEEN = String.raw`(?:\s*,\s*|\s+)`;
const FUNCTIONAL = new RegExp(
  String.raw`^(?:rgba?|hsla?)\(\s*${NUMBER}${BETWEEN}${NUMBER}${BETWEEN}${NUMBER}(?:\s*[,/]\s*${NUMBER})?\s*\)$`,
  'iu',
);
const NAMED = /^[a-z]{3,32}$/iu;

export function notebookMarkColor(value: unknown): string | undefined {
  if (typeof value !== 'string' || value.length > MAX_LENGTH * 4) return undefined;
  const color = value.trim();
  if (color.length > MAX_LENGTH) return undefined;
  return HEX.test(color) || FUNCTIONAL.test(color) || NAMED.test(color) ? color : undefined;
}

/** The same colour as Word's six hex digits (no `#`), or `undefined` when it has no plain hex or `rgb()` form. */
export function notebookMarkDocxColor(value: unknown): string | undefined {
  const color = notebookMarkColor(value);
  if (!color) return undefined;
  if (HEX.test(color)) {
    const digits = color.slice(1);
    return digits.length <= 4
      ? [...digits.slice(0, 3)].map((digit) => digit + digit).join('')
      : digits.slice(0, 6);
  }
  const rgb = /^rgba?\(\s*(\d{1,3})\s*[,\s]\s*(\d{1,3})\s*[,\s]\s*(\d{1,3})\b/iu.exec(color);
  if (!rgb) return undefined;
  const channels = rgb.slice(1, 4).map(Number);
  if (channels.some((channel) => channel > 255)) return undefined;
  return channels.map((channel) => channel.toString(16).padStart(2, '0')).join('');
}
