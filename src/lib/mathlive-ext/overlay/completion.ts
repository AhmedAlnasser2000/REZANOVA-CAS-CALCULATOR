// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// Completion (W0A-5 MATHLIVE1 part 5b; math input language spec §10): a prefix lookup in the declared names, the
// keywords and the built-in registry, never a prediction. It appears after two letters, or one right after a number
// (2.5h), never for a single letter alone. Tab inserts the chosen entry, the arrows choose, Escape closes; the
// focus stays in the field.
import type { MathfieldElement } from 'mathlive';
import type { FieldGeometry } from './layer';

/** An entry: what it shows, what it inserts, and where it comes from. */
export interface Completion { readonly label: string; readonly latex: string; readonly source: string }

/** The letters just before the caret (plain letters at the caret's depth), and whether a number precedes them. */
export function wordBeforeCaret(geometry: FieldGeometry, caret: number): { word: string; from: number; to: number; afterNumber: boolean } | undefined {
  const infos = geometry.infos;
  const depth = infos[caret]?.depth;
  let from = caret, word = '';
  while (from > 0) {
    const info = infos[from];
    const letter = info?.latex ?? '';
    if (info?.depth !== depth || !/^[A-Za-z]$/.test(letter)) break;
    word = `${letter}${word}`;
    from -= 1;
  }
  if (word === '') return undefined;
  const before = infos[from];
  return { word, from, to: caret, afterNumber: before?.depth === depth && /^[0-9.]$/.test(before?.latex ?? '') };
}

/**
 * The entries that begin with the word (two letters at least, or one after a number): the problem's own declared
 * names first, then the rest, shortest first within each.
 */
export function complete(word: string, afterNumber: boolean, entries: readonly Completion[]): Completion[] {
  if (word.length < (afterNumber ? 1 : 2)) return [];
  const rank = (e: Completion) => (e.source === 'declared' ? 0 : 1);
  return entries.filter(e => e.label.startsWith(word) && e.label !== word)
    .sort((a, b) => rank(a) - rank(b) || a.label.length - b.label.length || (a.label < b.label ? -1 : 1));
}

/** Inserts an entry in place of the word before the caret. */
export function insertCompletion(field: MathfieldElement, from: number, to: number, entry: Completion): void {
  field.selection = { ranges: [[from, to]], direction: 'forward' };
  field.insert(entry.latex, { insertionMode: 'replaceSelection', selectionMode: 'after', focus: true });
}
