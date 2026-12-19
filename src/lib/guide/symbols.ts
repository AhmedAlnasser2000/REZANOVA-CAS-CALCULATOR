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

const SYMBOL_OVERRIDES: Record<string, Partial<GuideSymbolRef>> = {
  'core-ans': {
    id: 'symbol-ans',
    meaning: 'Previous-answer notation. Check the destination before reusing a result.',
    articleIds: [],
  },
  'core-pi': {
    id: 'symbol-pi',
    meaning: 'Insert the constant π.',
  },
  'core-e': {
    id: 'symbol-e',
    meaning: 'Insert the constant e.',
  },
  'core-fraction': {
    id: 'symbol-fraction',
    meaning: 'Insert a structured fraction template.',
  },
  'core-sqrt': {
    id: 'symbol-sqrt',
    meaning: 'Insert a square-root template.',
  },
  'core-power': {
    id: 'symbol-power',
    meaning: 'Insert a power/exponent placeholder.',
  },
  'alg-nth-root': {
    id: 'symbol-nth-root',
    meaning: 'Insert an nth-root template.',
  },
  'alg-abs': {
    id: 'symbol-abs',
    meaning: 'Insert an absolute-value template.',
  },
  'alg-group-power': {
    id: 'symbol-group-power',
    meaning: 'Raise a grouped expression to a power.',
  },
  'alg-square': {
    id: 'symbol-square',
    meaning: 'Square the previous expression or placeholder.',
  },
  'alg-cube': {
    id: 'symbol-cube',
    meaning: 'Cube the previous expression or placeholder.',
  },
  'rel-equal': {
    id: 'symbol-equal',
    meaning: 'Equation relation used for solving and equality notation.',
    articleIds: ['algebra-new-equation'],
  },
  'rel-not-equal': {
    id: 'symbol-not-equal',
    meaning: 'Not-equal relation notation.',
    articleIds: ['algebra-new-equation'],
  },
  'rel-less': {
    id: 'symbol-less',
    meaning: 'Less-than relation notation.',
    articleIds: ['algebra-new-equation'],
  },
  'rel-greater': {
    id: 'symbol-greater',
    meaning: 'Greater-than relation notation.',
    articleIds: ['algebra-new-equation'],
  },
  'rel-less-equal': {
    id: 'symbol-less-equal',
    meaning: 'Less-than-or-equal relation notation.',
    articleIds: ['algebra-new-equation'],
  },
  'rel-greater-equal': {
    id: 'symbol-greater-equal',
    meaning: 'Greater-than-or-equal relation notation.',
    articleIds: ['algebra-new-equation'],
  },
  'greek-sigma': {
    id: 'symbol-greek-sigma',
    meaning: 'Greek capital sigma used as a variable or notation symbol, not summation.',
    articleIds: [],
  },
  'disc-sum': {
    id: 'symbol-sum',
    meaning: 'Finite summation operator with explicit index and bounds.',
    articleIds: [],
  },
  'disc-product': {
    id: 'symbol-product',
    meaning: 'Finite product operator with explicit index and bounds.',
    articleIds: [],
  },
  'disc-factorial': {
    id: 'symbol-factorial',
    meaning: 'Factorial for non-negative integers.',
    articleIds: [],
  },
  'comb-ncr': {
    id: 'symbol-ncr',
    meaning: 'Combination count when order does not matter.',
    articleIds: [],
  },
  'comb-npr': {
    id: 'symbol-npr',
    meaning: 'Permutation count when order matters.',
    articleIds: [],
  },
  'calc-derivative': {
    id: 'symbol-derivative',
    meaning: 'Derivative with respect to x.',
    articleIds: [],
  },
  'calc-derivative-at-point': {
    id: 'symbol-derivative-point',
    meaning: 'Derivative evaluated at a numeric point.',
    articleIds: [],
  },
  'calc-integral': {
    id: 'symbol-integral',
    meaning: 'Indefinite integral template.',
    articleIds: ['integrate'],
  },
  'calc-definite-integral': {
    id: 'symbol-definite-integral',
    meaning: 'Definite integral with numeric lower and upper bounds.',
    articleIds: [],
  },
  'calc-limit': {
    id: 'symbol-limit',
    meaning: 'Limit near a numeric target.',
    articleIds: [],
  },
  'fn-sin': {
    id: 'symbol-sin',
    meaning: 'Insert a structured sin() function.',
    articleIds: [],
  },
  'trig-sin': {
    id: 'symbol-sin',
    meaning: 'Insert a structured sin() function.',
    articleIds: [],
  },
  'fn-cos': {
    id: 'symbol-cos',
    meaning: 'Insert a structured cos() function.',
    articleIds: [],
  },
  'trig-cos': {
    id: 'symbol-cos',
    meaning: 'Insert a structured cos() function.',
    articleIds: [],
  },
  'fn-tan': {
    id: 'symbol-tan',
    meaning: 'Insert a structured tan() function.',
    articleIds: [],
  },
  'trig-tan': {
    id: 'symbol-tan',
    meaning: 'Insert a structured tan() function.',
    articleIds: [],
  },
  'trig-pi': {
    id: 'symbol-pi',
    meaning: 'Insert the constant pi.',
    articleIds: [],
  },
  'fn-log': {
    id: 'symbol-log',
    meaning: 'Logarithm. In Equation plain log is natural. Use the log₁₀ key for base 10.',
    articleIds: [],
  },
  'fn-ln': {
    id: 'symbol-ln',
    meaning: 'Insert a structured natural-log function.',
    articleIds: [],
  },
  'trig-asin': {
    id: 'symbol-asin',
    meaning: 'Insert the inverse sine function.',
    articleIds: [],
  },
  'trig-acos': {
    id: 'symbol-acos',
    meaning: 'Insert the inverse cosine function.',
    articleIds: [],
  },
  'trig-atan': {
    id: 'symbol-atan',
    meaning: 'Insert the inverse tangent function.',
    articleIds: [],
  },
  'trig-degree': {
    id: 'symbol-degree',
    meaning: 'Insert the degree symbol for angle notation.',
    articleIds: [],
  },
  'trig-radian': {
    id: 'symbol-radian',
    meaning: 'Insert a radian label.',
    articleIds: [],
  },
  'trig-product-to-sum': {
    id: 'symbol-product-to-sum',
    meaning: 'Insert product-to-sum identity notation.',
    articleIds: [],
  },
  'trig-sum-to-product': {
    id: 'symbol-sum-to-product',
    meaning: 'Insert sum-to-product identity notation.',
    articleIds: [],
  },
  'trig-sine-rule': {
    id: 'symbol-sine-rule',
    meaning: 'Insert the sine rule identity.',
    articleIds: [],
  },
  'trig-cosine-rule': {
    id: 'symbol-cosine-rule',
    meaning: 'Insert the cosine rule identity.',
    articleIds: [],
  },
  'geom-area': {
    id: 'symbol-geometry-area',
    meaning: 'Insert area notation.',
    articleIds: [],
  },
  'geom-perimeter': {
    id: 'symbol-geometry-perimeter',
    meaning: 'Insert perimeter notation.',
    articleIds: [],
  },
  'geom-volume': {
    id: 'symbol-geometry-volume',
    meaning: 'Insert volume notation.',
    articleIds: [],
  },
  'geom-circle-area': {
    id: 'symbol-circle-area',
    meaning: 'Insert the circle-area pattern pi r^2.',
    articleIds: [],
  },
  'geom-circumference': {
    id: 'symbol-circumference',
    meaning: 'Insert the circumference pattern 2 pi r.',
    articleIds: [],
  },
  'geom-heron': {
    id: 'symbol-heron',
    meaning: 'Insert Heron-formula notation.',
    articleIds: [],
  },
  'geom-point': {
    id: 'symbol-point',
    meaning: 'Insert a coordinate point template.',
    articleIds: [],
  },
  'geom-distance': {
    id: 'symbol-distance',
    meaning: 'Insert the distance-formula pattern.',
    articleIds: [],
  },
  'geom-midpoint': {
    id: 'symbol-midpoint',
    meaning: 'Insert midpoint-formula notation.',
    articleIds: [],
  },
  'geom-slope': {
    id: 'symbol-slope',
    meaning: 'Insert slope-formula notation.',
    articleIds: [],
  },
  'geom-line-standard': {
    id: 'symbol-line-standard',
    meaning: 'Insert the standard line form Ax+By=C.',
    articleIds: [],
  },
  'lin-matrix-template': {
    id: 'symbol-matrix-template',
    meaning: 'Insert a structured matrix template for notation and reuse.',
    articleIds: [],
  },
  'lin-vector-template': {
    id: 'symbol-vector-template',
    meaning: 'Insert a structured vector template for notation and reuse.',
    articleIds: [],
  },
  'lin-transpose': {
    id: 'symbol-transpose',
    meaning: 'Insert transpose notation.',
    articleIds: [],
  },
  'lin-inverse': {
    id: 'symbol-inverse',
    meaning: 'Insert inverse notation.',
    articleIds: [],
  },
  'lin-det': {
    id: 'symbol-det',
    meaning: 'Insert determinant notation.',
    articleIds: [],
  },
  'lin-dot': {
    id: 'symbol-dot',
    meaning: 'Insert a dot-product template.',
    articleIds: [],
  },
  'lin-cross': {
    id: 'symbol-cross',
    meaning: 'Insert a cross-product template.',
    articleIds: [],
  },
  'lin-norm': {
    id: 'symbol-norm',
    meaning: 'Insert norm notation.',
    articleIds: [],
  },
};

function keyToLatex(key: KeyboardKeySpec) {
  return key.action.kind === 'insert-latex' || key.action.kind === 'insert-template'
    ? key.action.latex
    : '';
}

function inferMeaning(key: KeyboardKeySpec) {
  if (/^\d+$/.test(key.label)) {
    return `Insert digit ${key.label}.`;
  }

  const generic: Record<string, string> = {
    '+': 'Insert the plus operator.',
    '−': 'Insert the minus operator.',
    '×': 'Insert the multiplication operator.',
    '÷': 'Insert the division operator.',
    '(': 'Insert a left parenthesis.',
    ')': 'Insert a right parenthesis.',
    ',': 'Insert a comma separator.',
    '.': 'Insert a decimal point.',
  };

  return generic[key.label] ?? `Insert ${key.label}.`;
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
    ['∀','forall','For all real values of the bound variable.'],
    ['∃','exists','There exists at least one real value.'],
    ['∧','land','Logical and requires both conditions.'],
    ['∨','lor','Logical or accepts either condition.'],
    ['¬','neg','Logical negation reverses a condition.'],
  ].map(([label, command, meaning]) => ({
    id: 'logic-' + command, label, meaning, latex: '\\' + command, keyboardPageId: 'Equation · Logic',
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
        meaning: override.meaning ?? inferMeaning(key),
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
