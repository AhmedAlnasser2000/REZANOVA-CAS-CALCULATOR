// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// Declared names snapping to one token (W0A-5 MATHLIVE1 part 5a; math input language spec §10): when the letters
// just typed exactly equal a declared name of two or more letters, MathLive's shortcut hook replaces them with
// `\mathit{name}`, one joined italic token that the binder reads as that name (names.rs: `\mathit` words give the same
// parts as the letters typed one by one). Smart mode stays off: undeclared words and partial names never snap.
//
// MathLive offers the hook the letters typed since the last non-letter key, longest run first, after its own
// shortcuts (so `kmass` snaps its `mass`, as the binder's split reads it). Backspace right after a snap removes the
// token's last letter, inside it (`\mathit{mas}`), as it does after MathLive's own shortcuts (α from `alpha` goes
// whole); the shortened word is no longer the declared name. A declared name that begins another declared name
// (`ma` beside `mass`) never snaps: it would fire before the longer name could be typed.
import type { MathfieldElement } from 'mathlive';

const NAME = /^[A-Za-z]{2,}$/;

/** The declared names that snap: plain multi-letter names that do not begin another declared name. */
export function snappingNames(declared: Iterable<string>): Set<string> {
  const names = [...new Set([...declared].filter(n => NAME.test(n)))];
  return new Set(names.filter(n => !names.some(m => m !== n && m.startsWith(n))));
}

/** A MathLive `onInlineShortcut` hook snapping these declared names. */
export function declaredNameShortcut(declared: Iterable<string>): NonNullable<MathfieldElement['onInlineShortcut']> {
  const snap = snappingNames(declared);
  return (_field, candidate) => (snap.has(candidate) ? `\\mathit{${candidate}}` : '');
}
