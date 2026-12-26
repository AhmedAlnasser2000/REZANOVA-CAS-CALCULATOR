// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { KEYBOARD_PAGE_SPECS } from '../virtual-keyboard/catalog';
import type {
  CapabilityId,
  GuideArticleId,
  GuideSymbolRef,
  KeyboardKeySpec,
} from '../../types/calculator';

/** The article a symbol links to by default, by its key's capability: individual keys may override the default. */
const DEFAULT_ARTICLES_BY_CAPABILITY: Partial<Record<CapabilityId, GuideArticleId[]>> = {
  'algebra-core': ['algebra-new-equation'],
};

/** Shorter ids, the article a key leads to, and what the keys of workspaces being rebuilt mean. The meaning of every
    other symbol stands in symbol-list.ts. */
const SYMBOL_OVERRIDES: Record<string, Partial<GuideSymbolRef>> = {
  'core-ans': { id: 'symbol-ans' },
  'core-pi': { id: 'symbol-pi' },
  'core-e': { id: 'symbol-e' },
  'core-fraction': { id: 'symbol-fraction' },
  'core-sqrt': { id: 'symbol-sqrt' },
  'core-power': { id: 'symbol-power' },
  'alg-nth-root': { id: 'symbol-nth-root' },
  'alg-abs': { id: 'symbol-abs' },
  'alg-group-power': { id: 'symbol-group-power' },
  'alg-square': { id: 'symbol-square' },
  'alg-cube': { id: 'symbol-cube' },
  'rel-equal': { id: 'symbol-equal', articleIds: ['algebra-new-equation'] },
  'rel-not-equal': { id: 'symbol-not-equal', articleIds: ['algebra-new-equation'] },
  'rel-less': { id: 'symbol-less', articleIds: ['algebra-new-equation'] },
  'rel-greater': { id: 'symbol-greater', articleIds: ['algebra-new-equation'] },
  'rel-less-equal': { id: 'symbol-less-equal', articleIds: ['algebra-new-equation'] },
  'rel-greater-equal': { id: 'symbol-greater-equal', articleIds: ['algebra-new-equation'] },
  'greek-sigma': { id: 'symbol-greek-sigma' },
  'disc-sum': { id: 'symbol-sum' },
  'disc-product': { id: 'symbol-product' },
  'disc-factorial': { id: 'symbol-factorial' },
  'comb-ncr': { id: 'symbol-ncr' },
  'comb-npr': { id: 'symbol-npr' },
  'calc-derivative': { id: 'symbol-derivative' },
  'calc-derivative-at-point': { id: 'symbol-derivative-point' },
  'calc-integral': { id: 'symbol-integral', articleIds: ['integrate'] },
  'calc-definite-integral': { id: 'symbol-definite-integral' },
  'calc-limit': { id: 'symbol-limit' },
  'fn-sin': { id: 'symbol-sin' },
  'trig-sin': { id: 'symbol-sin', meaning: 'Structured sin() function' },
  'fn-cos': { id: 'symbol-cos' },
  'trig-cos': { id: 'symbol-cos', meaning: 'Structured cos() function' },
  'fn-tan': { id: 'symbol-tan' },
  'trig-tan': { id: 'symbol-tan', meaning: 'Structured tan() function' },
  'trig-pi': { id: 'symbol-pi', meaning: 'Constant pi' },
  'fn-log': { id: 'symbol-log' },
  'fn-ln': { id: 'symbol-ln' },
  'trig-asin': { id: 'symbol-asin', meaning: 'Inverse sine function' },
  'trig-acos': { id: 'symbol-acos', meaning: 'Inverse cosine function' },
  'trig-atan': { id: 'symbol-atan', meaning: 'Inverse tangent function' },
  'trig-degree': { id: 'symbol-degree', meaning: 'Degree symbol for angle notation' },
  'trig-radian': { id: 'symbol-radian', meaning: 'Radian label' },
  'trig-product-to-sum': { id: 'symbol-product-to-sum', meaning: 'Product-to-sum identity notation' },
  'trig-sum-to-product': { id: 'symbol-sum-to-product', meaning: 'Sum-to-product identity notation' },
  'trig-sine-rule': { id: 'symbol-sine-rule', meaning: 'Sine rule identity' },
  'trig-cosine-rule': { id: 'symbol-cosine-rule', meaning: 'Cosine rule identity' },
  'geom-area': { id: 'symbol-geometry-area', meaning: 'Area notation' },
  'geom-perimeter': { id: 'symbol-geometry-perimeter', meaning: 'Perimeter notation' },
  'geom-volume': { id: 'symbol-geometry-volume', meaning: 'Volume notation' },
  'geom-circle-area': { id: 'symbol-circle-area', meaning: 'Circle-area pattern pi r^2' },
  'geom-circumference': { id: 'symbol-circumference', meaning: 'Circumference pattern 2 pi r' },
  'geom-heron': { id: 'symbol-heron', meaning: 'Heron-formula notation' },
  'geom-point': { id: 'symbol-point', meaning: 'Coordinate point template' },
  'geom-distance': { id: 'symbol-distance', meaning: 'Distance-formula pattern' },
  'geom-midpoint': { id: 'symbol-midpoint', meaning: 'Midpoint-formula notation' },
  'geom-slope': { id: 'symbol-slope', meaning: 'Slope-formula notation' },
  'geom-line-standard': { id: 'symbol-line-standard', meaning: 'Standard line form Ax+By=C' },
  'lin-matrix-template': { id: 'symbol-matrix-template', meaning: 'Structured matrix template for notation and reuse' },
  'lin-vector-template': { id: 'symbol-vector-template', meaning: 'Structured vector template for notation and reuse' },
  'lin-transpose': { id: 'symbol-transpose', meaning: 'Transpose notation' },
  'lin-inverse': { id: 'symbol-inverse', meaning: 'Inverse notation' },
  'lin-det': { id: 'symbol-det', meaning: 'Determinant notation' },
  'lin-dot': { id: 'symbol-dot', meaning: 'Dot-product template' },
  'lin-cross': { id: 'symbol-cross', meaning: 'Cross-product template' },
  'lin-norm': { id: 'symbol-norm', meaning: 'Norm notation' },
};

function keyToLatex(key: KeyboardKeySpec) {
  return key.action.kind === 'insert-latex' || key.action.kind === 'insert-template'
    ? key.action.latex
    : '';
}

function isLookupCandidate(key: KeyboardKeySpec) {
  return key.action.kind === 'insert-latex' || key.action.kind === 'insert-template';
}

function isGuideSupportLevel(
  supportLevel: KeyboardKeySpec['supportLevel'],
): supportLevel is GuideSymbolRef['supportLevel'] {
  return supportLevel === 'insert' || supportLevel === 'numeric' || supportLevel === 'symbolic';
}

export function getActiveGuideSymbols(enabledCapabilities: readonly CapabilityId[]): GuideSymbolRef[] {
  const symbols: GuideSymbolRef[] = [
    ['∀', 'forall'], ['∃', 'exists'], ['∧', 'land'], ['∨', 'lor'], ['¬', 'neg'],
  ].map(([label, command]) => ({
    id: 'logic-' + command, label, meaning: label!, latex: '\\' + command, keyboardPageId: 'Equation · Logic',
    supportLevel: 'insert', articleIds: ['logic-rows'], active: true,
  }));

  for (const page of KEYBOARD_PAGE_SPECS) {
    if (!enabledCapabilities.includes(page.capability)) {
      continue;
    }

    for (const key of page.rows.flat()) {
      if (!isLookupCandidate(key)) {
        continue;
      }

      const override = SYMBOL_OVERRIDES[key.id] ?? {};
      const supportLevel = override.supportLevel ?? key.supportLevel;
      if (!isGuideSupportLevel(supportLevel)) {
        continue;
      }

      symbols.push({
        id: override.id ?? `symbol-${key.id}`,
        label: key.label,
        latex: override.latex ?? keyToLatex(key),
        keyboardPageId: override.keyboardPageId ?? page.id,
        supportLevel,
        meaning: override.meaning ?? key.label,
        articleIds: override.articleIds ?? DEFAULT_ARTICLES_BY_CAPABILITY[key.capability] ?? [],
        active: override.active ?? true,
      });
    }
  }

  for (const symbol of symbols) {
    if (!symbol.articleIds.length) symbol.articleIds = ['notation'];
  }
  return symbols
    .filter((symbol) => symbol.active)
    .filter((symbol, index, list) => list.findIndex((candidate) => candidate.id === symbol.id) === index)
    .sort((left, right) => left.label.localeCompare(right.label));
}
