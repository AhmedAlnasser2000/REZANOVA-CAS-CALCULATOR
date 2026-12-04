import { parseSignedNumberInput } from '../../numeric/signed-number';
import { boxLatex, isFiniteNumber, isNodeArray } from '../../symbolic-engine/patterns';
import { EPSILON } from './constants';

/**
 * The trigonometric forms the range proofs recognise: an exact ratio written in LaTeX, a sine, cosine or tangent call,
 * and its square. Moved here from the Trigonometry workspace's library (G1 STRIP1, 2026-12-04), unchanged.
 */

export type TrigFunctionKind = 'sin' | 'cos' | 'tan';

export type TrigCallMatch = {
  kind: TrigFunctionKind;
  argument: unknown;
  argumentLatex: string;
};

export type TrigSquareMatch = TrigCallMatch;

const EXACT_RATIO_VALUES: Array<{ latex: string; value: number }> = [
  { latex: '-1', value: -1 },
  { latex: '-\\frac{\\sqrt{3}}{2}', value: -Math.sqrt(3) / 2 },
  { latex: '-\\frac{\\sqrt{2}}{2}', value: -Math.SQRT1_2 },
  { latex: '-\\frac{1}{2}', value: -0.5 },
  { latex: '-\\frac{\\sqrt{3}}{3}', value: -Math.sqrt(3) / 3 },
  { latex: '-\\sqrt{3}', value: -Math.sqrt(3) },
  { latex: '0', value: 0 },
  { latex: '\\frac{1}{2}', value: 0.5 },
  { latex: '\\frac{\\sqrt{2}}{2}', value: Math.SQRT1_2 },
  { latex: '\\frac{\\sqrt{3}}{2}', value: Math.sqrt(3) / 2 },
  { latex: '\\frac{\\sqrt{3}}{3}', value: Math.sqrt(3) / 3 },
  { latex: '1', value: 1 },
  { latex: '\\sqrt{3}', value: Math.sqrt(3) },
];

function normalizeLatex(latex: string) {
  return latex
    .trim()
    .replace(/\s+/g, '')
    .replaceAll('\\left', '')
    .replaceAll('\\right', '')
    .replaceAll('\\cdot', '')
    .replaceAll('\\operatorname{rad}', 'rad')
    .replaceAll('^{\\circ}', 'deg');
}

/** The value of an exact ratio (`\frac{\sqrt{3}}{2}`, `-1`, `\frac{3}{4}`) or a plain signed number, else null. */
export function parseSupportedRatio(latex: string) {
  const normalized = normalizeLatex(latex);
  for (const entry of EXACT_RATIO_VALUES) {
    if (normalizeLatex(entry.latex) === normalized) {
      return entry.value;
    }
  }

  const fractionMatch = normalized.match(/^\\frac\{([+-]?\d+(?:\.\d+)?)\}\{([+-]?\d+(?:\.\d+)?)\}$/);
  if (fractionMatch) {
    const numerator = Number(fractionMatch[1]);
    const denominator = Number(fractionMatch[2]);
    if (Number.isFinite(numerator) && Number.isFinite(denominator) && Math.abs(denominator) > EPSILON) {
      return numerator / denominator;
    }
  }

  const numeric = parseSignedNumberInput(normalized);
  return numeric;
}

/** A MathJSON `Sin`, `Cos` or `Tan` call, with its argument and the argument's LaTeX. */
export function matchTrigCall(node: unknown): TrigCallMatch | null {
  if (!isNodeArray(node) || node.length !== 2 || typeof node[0] !== 'string') {
    return null;
  }

  const [operator, argument] = node;
  const kind =
    operator === 'Sin'
      ? 'sin'
      : operator === 'Cos'
        ? 'cos'
        : operator === 'Tan'
          ? 'tan'
          : null;
  if (!kind) {
    return null;
  }

  return {
    kind,
    argument,
    argumentLatex: boxLatex(argument),
  };
}

/** A trigonometric call squared: `["Power", ["Sin", …], 2]`. */
export function matchTrigSquare(node: unknown): TrigSquareMatch | null {
  if (!isNodeArray(node) || node[0] !== 'Power' || node.length !== 3 || !isFiniteNumber(node[2]) || node[2] !== 2) {
    return null;
  }

  return matchTrigCall(node[1]);
}
