// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// The suggestions of a `constant` row's meaning slot and of the meaning menu's "More constants…" (W0A-8 CONSTANT1;
// user decisions 2026-12-03: typed with IDE-style suggestions, plus a ▾ list). A lookup in the input language's
// meaning registry (its meanings document), never a prediction:
// - only what a `constant` row takes (mathematical and physical constants, never infinity, a set or a plain name);
// - the symbol's conventional constants first (q: the elementary charge; j: the imaginary unit), then the rest, in
//   registry order;
// - with text typed, every word must begin a word of the name or the id ("charge" finds the elementary charge,
//   "boltz" Boltzmann's constant); an exact name or id comes first.

/** A meaning as the meanings document gives it (the fields the suggestions need). */
export interface MeaningChoice {
  readonly id: string;
  readonly name: string;
  readonly symbols: readonly string[];
  readonly constant: boolean;
}

/** A symbol's plain form, as the registry writes conventional symbols: `k_{\mathrm{B}}` → `k_B`. */
export function plainSymbol(latex: string): string {
  let s = latex;
  for (const w of ['\\mathrm{', '\\mathit{', '\\text{', '\\textrm{', '\\textit{', '\\operatorname{']) s = s.split(w).join('{');
  return s.replace(/[{} ]/g, '');
}

const words = (text: string) => text.toLowerCase().split(/[\s-]+/).filter(w => w !== '' && w !== 'the');
/** A name without its leading "the", lower case. */
const bare = (name: string) => name.toLowerCase().replace(/^the\s+/, '').trim();

/** The constants for a symbol and the text typed, best first. */
export function searchMeanings(entries: readonly MeaningChoice[], symbol: string, text: string): MeaningChoice[] {
  const plain = plainSymbol(symbol), typed = words(text), query = bare(text);
  const matches = (m: MeaningChoice) => {
    if (typed.length === 0) return true;
    const own = [...words(m.name), ...m.id.split('-')];
    return typed.every(w => own.some(o => o.startsWith(w)));
  };
  const rank = (m: MeaningChoice) =>
    (query !== '' && (m.id === query || bare(m.name) === query) ? 0 : 2) + (m.symbols.includes(plain) ? 0 : 1);
  return entries
    .map((m, k) => ({ m, k }))
    .filter(({ m }) => m.constant && matches(m))
    .sort((a, b) => rank(a.m) - rank(b.m) || a.k - b.k)
    .map(({ m }) => m);
}

/** The entry a slot's text names exactly (its id, or its name with or without "the"), if any. */
export function exactMeaning(entries: readonly MeaningChoice[], text: string): MeaningChoice | undefined {
  const query = bare(text);
  return query === '' ? undefined : entries.find(m => m.constant && (m.id === query || bare(m.name) === query));
}
