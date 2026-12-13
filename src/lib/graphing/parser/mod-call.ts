// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// mod typed as a function (GRAPH-MODROUND1 gate 2, user decision 2026-12-05).
// Compute Engine reads \bmod only between two operands, and the math field
// turns the typed letters "mod" into \bmod, so typing mod(x,3) gives
// \bmod\left(x,3\right), which it reads as an error. This pass turns the
// function spellings into the Mod operator on the structural tree:
//   \bmod(a, b), \operatorname{mod}(a, b)   →  Mod(a, b)
//   L \bmod (a, b)                          →  L · Mod(a, b)
// A pair in brackets cannot be a divisor, so the second line has one reading.
// The infix spelling a \bmod b is left as it is. To be revisited when the
// shared input layer replaces this reading.

const MOD_COMMAND = String.raw`'\bmod'`;

const isNode = (value: unknown): value is unknown[] => Array.isArray(value) && typeof value[0] === 'string';

/** The name of mod before its brackets: the symbol `mod`, or the error node Compute Engine leaves for a leading \bmod. */
function isModName(value: unknown) {
  if (value === 'mod') return true;
  if (!isNode(value) || value[0] !== 'Error' || value.length !== 3) return false;
  const origin = value[2];
  return value[1] === "'unexpected-command'" && isNode(origin) && origin[0] === 'LatexString' && origin[1] === MOD_COMMAND;
}

/** Mod(a, b) for a bracketed pair (a, b); for a pair raised to a power, the power of Mod(a, b). */
function modCall(value: unknown): unknown[] | null {
  if (!isNode(value)) return null;
  if (value[0] === 'Power' && value.length === 3) {
    const base = modCall(value[1]);
    return base && base[0] === 'Mod' ? ['Power', base, value[2]] : null;
  }
  if (value[0] !== 'Delimiter' || value.length !== 3) return null;
  const [, body, delimiters] = value;
  if (typeof delimiters !== 'string' || !delimiters.includes(',') || !isNode(body) || body[0] !== 'Sequence' || body.length !== 3) return null;
  return ['Mod', body[1], body[2]];
}

/** Rewrites the function spellings of mod, innermost first. Depth is bounded by the parser's validated tree depth. */
export function readGraphModCalls(value: unknown): unknown {
  if (!isNode(value)) return value;
  const [head, ...rest] = value;
  const operands = rest.map(readGraphModCalls);
  if (head === 'InvisibleOperator') {
    const factors: unknown[] = [];
    for (let index = 0; index < operands.length; index += 1) {
      const call = isModName(operands[index]) && index + 1 < operands.length ? modCall(operands[index + 1]) : null;
      if (call) { factors.push(call); index += 1; } else factors.push(operands[index]);
    }
    if (factors.length === operands.length) return [head, ...operands];
    return factors.length === 1 ? factors[0] : [head, ...factors];
  }
  if (head === 'Mod' && operands.length === 2) {
    const call = modCall(operands[1]);
    if (call) return ['Multiply', operands[0], call];
  }
  return [head, ...operands];
}
