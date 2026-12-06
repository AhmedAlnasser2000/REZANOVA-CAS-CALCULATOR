// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// The binder's warning and hint rules, the ones a user may hide (W0B-1 WIRING1 part 1b; user decision 2026-12-05:
// errors are never hidden). A copy of the rules document's warnings and hints (`ri_rules()`, titles from
// `Rule::title` in crates/rezanova-input/src/bind/rules.rs), kept here so Settings needs no WebAssembly; a test
// requires it to match the module exactly.

export interface HideableRule { readonly id: string; readonly level: 'warning' | 'hint'; readonly title: string }

export const HIDEABLE_RULES: readonly HideableRule[] = [
  { id: 'shadowing', level: 'warning', title: 'A declaration hiding a constant or a built-in' },
  { id: 'unused', level: 'warning', title: 'A declaration used nowhere' },
  { id: 'no-initial-values', level: 'hint', title: 'A sequence with no initial values' },
  { id: 'partial-degrees', level: 'hint', title: 'Degrees on part of a sum' },
  { id: 'slash-degree', level: 'hint', title: 'Degrees after a slash fraction' },
  { id: 'degree-on-inverse', level: 'hint', title: 'Degrees on an inverse trigonometric result' },
  { id: 'invisible-fence', level: 'warning', title: 'A bracket closed by an invisible fence' },
  { id: 'relation-both-ways', level: 'warning', title: 'A chain of relations pointing both ways' },
  { id: 'formatting-only', level: 'hint', title: 'Spacing and display commands' },
  { id: 'case-only', level: 'warning', title: 'Names that differ only in case' },
  { id: 'look-alike', level: 'warning', title: 'Names that differ only by a look-alike letter' },
  { id: 'index-i', level: 'hint', title: 'i as a sum\'s index beside the imaginary unit' },
  { id: 'two-meanings', level: 'hint', title: 'One letter with two meanings' },
  { id: 'duplicate-row', level: 'warning', title: 'A row repeating an earlier row' },
  { id: 'repeated-guard', level: 'hint', title: 'A row repeating a declaration\'s condition' },
  { id: 'bound-and-free', level: 'warning', title: 'A bound variable that is also a name elsewhere' },
  { id: 'duplicate-constant', level: 'warning', title: 'A constant row repeated' },
  { id: 'constant-two-names', level: 'warning', title: 'One constant under two names' },
  { id: 'e-power', level: 'warning', title: 'A declared e raised to a power with a letter' },
  { id: 'constant-shadows', level: 'hint', title: 'A constant row giving e, i or π another meaning' },
  { id: 'unusual-symbol', level: 'hint', title: 'An unusual symbol for a constant' },
];

const HIDEABLE = new Map(HIDEABLE_RULES.map(r => [r.id, r]));

/** The hideable rule with this id, or undefined (errors and readings are never hidden). */
export const hideableRule = (id: string): HideableRule | undefined => HIDEABLE.get(id);

/** A stored list of hidden rules, kept to hideable ids, each once, in the list's order. */
export function sanitizeHiddenRules(ids: readonly unknown[]): string[] {
  const out: string[] = [];
  for (const id of ids) if (typeof id === 'string' && HIDEABLE.has(id) && !out.includes(id)) out.push(id);
  return out;
}
