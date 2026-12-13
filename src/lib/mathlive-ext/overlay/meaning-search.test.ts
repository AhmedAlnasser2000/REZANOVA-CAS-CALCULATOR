// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// The meaning slot's suggestions (W0A-8 CONSTANT1).
import { describe, expect, it } from 'vitest';
import { exactMeaning, plainSymbol, searchMeanings, type MeaningChoice } from './meaning-search';

// A slice of the registry, in its order.
const entries: MeaningChoice[] = [
  { id: 'euler-e', name: "Euler's number", symbols: ['e'], constant: true },
  { id: 'imaginary-i', name: 'the imaginary unit', symbols: ['i', 'j'], constant: true },
  { id: 'infinity', name: 'infinity', symbols: [], constant: false },
  { id: 'elementary-charge', name: 'the elementary charge', symbols: ['e', 'q', 'q_e'], constant: true },
  { id: 'boltzmann', name: "Boltzmann's constant", symbols: ['k', 'k_B'], constant: true },
  { id: 'reals', name: 'the real numbers', symbols: [], constant: false },
];
const ids = (ms: MeaningChoice[]) => ms.map(m => m.id);

describe('meaning search', () => {
  it('lists constants only, the symbol\'s conventional ones first', () => {
    expect(ids(searchMeanings(entries, 'q', ''))).toEqual(['elementary-charge', 'euler-e', 'imaginary-i', 'boltzmann']);
    expect(ids(searchMeanings(entries, 'j', ''))).toEqual(['imaginary-i', 'euler-e', 'elementary-charge', 'boltzmann']);
    expect(ids(searchMeanings(entries, 'k_{\\mathrm{B}}', ''))[0]).toBe('boltzmann');
    expect(ids(searchMeanings(entries, 'e', ''))).toEqual(['euler-e', 'elementary-charge', 'imaginary-i', 'boltzmann']);
  });

  it('matches every typed word at the start of a word of the name or id, an exact one first', () => {
    expect(ids(searchMeanings(entries, 'x', 'charge'))).toEqual(['elementary-charge']);
    expect(ids(searchMeanings(entries, 'x', 'boltz'))).toEqual(['boltzmann']);
    expect(ids(searchMeanings(entries, 'x', 'the elem ch'))).toEqual(['elementary-charge']);
    expect(ids(searchMeanings(entries, 'x', 'harge'))).toEqual([]);
    expect(ids(searchMeanings(entries, 'x', 'infinity'))).toEqual([]);
    expect(ids(searchMeanings(entries, 'e', 'e'))).toEqual(['euler-e', 'elementary-charge']);
  });

  it('finds the entry a text names exactly, and the plain form of a symbol', () => {
    expect(exactMeaning(entries, 'The Elementary Charge')?.id).toBe('elementary-charge');
    expect(exactMeaning(entries, 'boltzmann')?.id).toBe('boltzmann');
    expect(exactMeaning(entries, 'charge')).toBeUndefined();
    expect(exactMeaning(entries, 'reals')).toBeUndefined();
    expect(plainSymbol('k_{\\mathrm{B}}')).toBe('k_B');
    expect(plainSymbol('\\varepsilon_{0}')).toBe('\\varepsilon_0');
  });
});
