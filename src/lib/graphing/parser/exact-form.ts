// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { ComputeEngine } from '@cortex-js/compute-engine';
import type { SerializableMathJson } from '../../../types/calculator/math-payload-types';
import { graphNodeOperands, graphNodeOperator, graphSymbolName } from './structure';

const I: SerializableMathJson = ['Complex', 0, 1];
/** The letters that stand for a part begin so. `declared` holds those an engine already knows as numbers. */
const PART = 'zzpart'; const declared = new WeakMap<ComputeEngine, number>();

const isWhole = (exponent: unknown): boolean => {
  if (typeof exponent === 'number') return Number.isInteger(exponent);
  const operator = graphNodeOperator(exponent);
  return (operator === 'Negate' || operator === 'Delimiter') && isWhole(graphNodeOperands(exponent)[0]);
};

/** Whether a root, or a power that is not whole, stands anywhere in the formula. */
const holdsRoot = (node: unknown): boolean => {
  const operator = graphNodeOperator(node); const operands = graphNodeOperands(node);
  return operator === 'Root' || operator === 'Sqrt' || (operator === 'Power' && !isWhole(operands[1])) || operands.some(holdsRoot);
};

/**
 * Compute Engine's canonical form of a formula, with the same value for every complex number. Three of its steps change
 * the value, so it does not see what they would work on, only a letter in its place:
 *
 * - its arithmetic with i: 2(i − 2) becomes 2i, 1/(2i) becomes −i, and (z − i)/(z + i) has no value at all (it looks for
 *   a common factor of numbers that have none);
 * - (uᵃ)ᵇ becomes uᵃᵇ. For b that is not whole, (z³)^(1/2) and z^(3/2) differ in sign on part of the plane. For whole b
 *   the real graph can lose points: (eˣ/∛x)⁻² becomes x^(2/3)/e²ˣ, which has none left of 0;
 * - in a quotient it takes numbers out of roots: ∛(√2)/x becomes 1/x, and ∛(−1) becomes −1, which is not its complex value.
 */
export function exactCanonicalForm(engine: ComputeEngine, input: SerializableMathJson): { valid: boolean; mathJson: SerializableMathJson } {
  const parts = new Map<string, SerializableMathJson>(); const letters = new Map<string, string>(); let valid = true;
  const letterFor = (value: SerializableMathJson): string => {
    const key = JSON.stringify(value); const known = letters.get(key); if (known) return known;
    const letter = `${PART}${letters.size}`; letters.set(key, letter); parts.set(letter, value);
    if ((declared.get(engine) ?? 0) < letters.size) { engine.declare(letter, 'number'); declared.set(engine, letters.size); }
    return letter;
  };
  const canonical = (node: SerializableMathJson): SerializableMathJson => {
    const boxed = engine.box(veil(node)); valid &&= boxed.isValid; return boxed.json as SerializableMathJson;
  };
  const veil = (node: SerializableMathJson): SerializableMathJson => {
    const symbol = graphSymbolName(node); if (symbol === 'i' || symbol === 'ImaginaryUnit') return letterFor(I);
    const operator = graphNodeOperator(node); if (!operator) return node;
    const operands = graphNodeOperands(node) as SerializableMathJson[];
    if (operator === 'Complex') return letterFor([operator, ...operands]);
    if (operator === 'Power' && operands.length === 2 && graphNodeOperator(operands[0]) && (!isWhole(operands[1]) || holdsRoot(operands[0]))) return [operator, letterFor(canonical(operands[0]!)), veil(operands[1]!)];
    if ((operator === 'Sqrt' || operator === 'Root') && graphNodeOperator(operands[0])) return [operator, letterFor(canonical(operands[0]!)), ...operands.slice(1).map(veil)];
    return [operator, ...operands.map(veil)];
  };
  const unveil = (node: SerializableMathJson): SerializableMathJson => {
    const part = typeof node === 'string' ? parts.get(node) : undefined; if (part !== undefined) return unveil(part);
    if (!Array.isArray(node)) return node;
    const [head, ...operands] = node as SerializableMathJson[]; return [head, ...operands.map(unveil)] as SerializableMathJson;
  };
  const mathJson = unveil(canonical(input)); return { valid, mathJson };
}
