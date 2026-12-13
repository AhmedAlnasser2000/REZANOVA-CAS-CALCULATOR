// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// Solver names for bound symbols (W0B-1 WIRING1, docs/architecture/equation/w0b1-wiring1-spec.md §3). The Equation
// core names symbols with plain identifiers, spelled as Compute Engine spelled them before the switch (x, x_1, alpha,
// theta_0), so answers print as they did. First written for the seam-1 comparison (W0A-4 part 4c-2).
import { markMath } from '../../input-language/text';
import { SYMBOL } from '../rows';

/** A name the solver cannot hold; the caller turns it into a refusal at the symbol. */
export class Unnamable extends Error {}

/** Wrappers that only style a subscript label: k_{\mathrm{B}} is k_B. */
const STYLE = /\\(?:mathrm|text|textrm|mathit|operatorname)\{([^{}]*)\}/g;

/**
 * A key's (or display's) solver symbol: x, x_1, alpha, theta_0, k_B, mass. Names that cannot be one symbol (styled
 * bases, primes, several parts) throw `Unnamable`.
 */
export function symbolName(key: string): string {
  // A name of several letters (mass, from \mathrm{mass} or a declaration) is one symbol.
  if (key.includes(' ')) {
    if (/^[A-Za-z]( [A-Za-z])+$/.test(key)) return key.replace(/ /g, '');
    throw new Unnamable('a name of several parts');
  }
  if (/^(bf|cal|sf):/.test(key)) throw new Unnamable('a styled name');
  if (key.includes("'")) throw new Unnamable('a primed name');
  const m = /^(\\?[A-Za-z]+)(?:_\{(.*)\}|_([A-Za-z0-9]))?$/.exec(key);
  if (!m) throw new Unnamable(`the name ${markMath(key)}`);
  const label = m[2] ?? m[3];
  const sub = label === undefined ? '' : `_${label.replace(STYLE, '$1').replace(/\\|\s|[{}]/g, '')}`;
  const name = `${m[1].replace(/^\\/, '')}${sub}`;
  if (!SYMBOL.test(name)) throw new Unnamable(`the name ${markMath(key)}`);
  return name;
}
