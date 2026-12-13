// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// GRAPH-KERNEL1 K1, gate G7a: the tape writer of the parity harness (specification §5: new TypeScript is limited
// to the harness, in tools/). It turns what today's TypeScript evaluator runs, a compiled postfix plan, into the
// kernel's tape (contract `rezanova-graph/tape` version 1, register form). It is never part of the app.
//
// Every formula is written twice (user decision, 2026-12-10):
//   - the TypeScript reading: each number is the double that TypeScript computes with, written out exactly, and
//     π, e and the golden ratio are their doubles. Both engines then evaluate the same function, so "the kernel is
//     never wider" can be held strictly;
//   - the true reading: each number is the decimal as it was typed, and π and e are the constants themselves. This
//     is what the kernel will be given from K6 on.
//
// The structure is the plan's, instruction by instruction, with TypeScript's own choices kept: a sum or a product
// of several operands is taken from the left, and a power is a whole power exactly where TypeScript's evaluator
// treats it as one (its exponent evaluates to a single whole number without any rounded operation).
import type { CompiledGraphExpressionPlan } from '../../src/lib/graphing/evaluator';
import { roundHalfEven } from '../../src/lib/graphing/evaluator/remainder';
import { graphNodeOperands, graphNodeOperator, graphSymbolName } from '../../src/lib/graphing/parser/structure';

export type Reading = 'typescript' | 'true';
export type TapeSymbol = { name: string; kind: 'box' | 'parameter' };
export type LaterPart = 'K2' | 'K4';

/** Where a literal of the plan came from: a typed number, or a named constant. */
export type LiteralOrigin = { kind: 'decimal'; text: string } | { kind: 'constant'; name: 'pi' | 'e' | 'golden' };

export type WrittenTape =
  | { ok: true; text: string; instructions: number; later: LaterPart | null }
  | { ok: false; reason: string };

const GOLDEN = (1 + Math.sqrt(5)) / 2;
const CONSTANTS = new Map<string, { name: 'pi' | 'e' | 'golden'; value: number }>([
  ['ExponentialE', { name: 'e', value: Math.E }],
  ['GoldenRatio', { name: 'golden', value: GOLDEN }],
  ['Pi', { name: 'pi', value: Math.PI }],
]);
const PLAIN_DECIMAL = /^[+-]?\d+(?:\.\d+)?(?:[eE][+-]?\d+)?$/u;

/** The kernel's limits (its exported constants; the harness reads them from the module and checks these). */
export const TAPE_LIMITS = { instructions: 512, symbols: 64 };

/** A double written out exactly as a decimal: 0.1 is 0.1000000000000000055511151231257827…, to its last digit. */
export function exactDecimal(value: number): string {
  if (!Number.isFinite(value)) throw new Error('only finite numbers have a decimal');
  if (value === 0) return '0';
  const view = new DataView(new ArrayBuffer(8));
  view.setFloat64(0, value);
  const bits = view.getBigUint64(0);
  const biased = Number((bits >> 52n) & 0x7ffn);
  const fraction = bits & ((1n << 52n) - 1n);
  const significand = biased === 0 ? fraction : fraction | (1n << 52n);
  const exponent = (biased === 0 ? 1 : biased) - 1075;
  let digits: string;
  if (exponent >= 0) {
    digits = (significand << BigInt(exponent)).toString();
  } else {
    // m / 2^k = m · 5^k / 10^k.
    const places = -exponent;
    const scaled = (significand * 5n ** BigInt(places)).toString().padStart(places + 1, '0');
    const whole = scaled.slice(0, scaled.length - places);
    const tail = scaled.slice(scaled.length - places).replace(/0+$/u, '');
    digits = tail.length > 0 ? `${whole}.${tail}` : whole;
  }
  return bits >> 63n === 1n ? `-${digits}` : digits;
}

/** A plain decimal as (sign, digits without zeros at either end, power of ten of the last digit); zero is ['', '', 0]. */
function canonicalDecimal(text: string): [string, string, number] {
  const match = /^([+-]?)(\d+)(?:\.(\d+))?(?:[eE]([+-]?\d+))?$/u.exec(text);
  if (!match) throw new Error(`not a plain decimal: ${text}`);
  const fraction = match[3] ?? '';
  let digits = (match[2] + fraction).replace(/^0+/u, '');
  let power = Number(match[4] ?? '0') - fraction.length;
  const trimmed = digits.replace(/0+$/u, '');
  power += digits.length - trimmed.length;
  digits = trimmed;
  if (digits.length === 0) return ['', '', 0];
  return [match[1] === '-' ? '-' : '', digits, power];
}

/** Whether a typed decimal is exactly this double (0.5 is; 0.1 is not). */
export function decimalIsExactly(text: string, value: number): boolean {
  const a = canonicalDecimal(text);
  const b = canonicalDecimal(exactDecimal(value));
  return a[0] === b[0] && a[1] === b[1] && a[2] === b[2];
}

/**
 * The origins of a plan's literals, in the plan's order: the same walk as the compiler's
 * (`src/lib/graphing/evaluator/compile.ts`), which takes operands from the left and a node after its operands.
 * Null when a number is not written as a plain decimal.
 */
export function literalOrigins(mathJson: unknown): LiteralOrigin[] | null {
  const origins: LiteralOrigin[] = [];
  // An explicit stack, as in the kernel's own walks; operands are pushed last-first so that they come off in order.
  const pending: unknown[] = [mathJson];
  while (pending.length > 0) {
    const node = pending.pop();
    if (typeof node === 'number') {
      origins.push({ kind: 'decimal', text: String(node) });
      continue;
    }
    if (node && typeof node === 'object' && !Array.isArray(node) && 'num' in node) {
      const text = (node as { num: unknown }).num;
      if (typeof text !== 'string' || !PLAIN_DECIMAL.test(text)) return null;
      origins.push({ kind: 'decimal', text });
      continue;
    }
    if (graphNodeOperator(node)) {
      const operands = graphNodeOperands(node);
      for (let index = operands.length - 1; index >= 0; index -= 1) pending.push(operands[index]);
      continue;
    }
    const symbol = graphSymbolName(node);
    const constant = symbol ? CONSTANTS.get(symbol) : undefined;
    if (constant) origins.push({ kind: 'constant', name: constant.name });
  }
  return origins;
}

const UNARY = new Map([['Abs', 'abs'], ['Ceil', 'ceil'], ['Floor', 'floor'], ['Negate', 'neg'], ['Round', 'round'], ['Sign', 'sign'], ['Sqrt', 'sqrt']]);
const FOLDED = new Map([['Add', 'add'], ['Max', 'max'], ['Min', 'min'], ['Multiply', 'mul']]);
const BINARY = new Map([['Divide', 'div'], ['Mod', 'mod'], ['Rational', 'div']]);
/** Operators of later parts of the kernel, under the names by which its loader refuses them. */
const LATER = new Map<string, [string, LaterPart]>([
  ['Arccos', ['acos', 'K2']], ['Arcosh', ['acosh', 'K2']], ['Arcsin', ['asin', 'K2']], ['Arctan', ['atan', 'K2']],
  ['Arsinh', ['asinh', 'K2']], ['Artanh', ['atanh', 'K2']], ['Cos', ['cos', 'K2']], ['Cosh', ['cosh', 'K2']],
  ['Cot', ['tan', 'K2']], ['Csc', ['sin', 'K2']], ['Exp', ['exp', 'K2']], ['Ln', ['ln', 'K2']], ['Log', ['log', 'K2']],
  ['Root', ['root', 'K2']], ['Sec', ['cos', 'K2']], ['Sin', ['sin', 'K2']], ['Sinh', ['sinh', 'K2']],
  ['Tan', ['tan', 'K2']], ['Tanh', ['tanh', 'K2']],
  ['Arg', ['arg', 'K4']], ['Complex', ['complex', 'K4']], ['Conjugate', ['conj', 'K4']],
  ['ImaginaryPart', ['im', 'K4']], ['Real', ['re', 'K4']], ['RealPart', ['re', 'K4']],
]);

/**
 * A value on the writer's stack. `point` is the single number that TypeScript's evaluator computes for it without
 * any rounded operation (a literal, and what negation, absolute value, the steps, the sign, the minimum and the
 * maximum make of such values); `exact` says that this number is also the true value of what was typed.
 */
type Slot = { at: number; point: number | null; exact: boolean };

const STEPS = new Map<string, (x: number) => number>([
  ['Abs', Math.abs], ['Ceil', Math.ceil], ['Floor', Math.floor], ['Negate', (x) => -x], ['Round', roundHalfEven], ['Sign', Math.sign],
]);

/** One plan as one tape. `origins` are the plan's literals as typed (`literalOrigins` of its expression). */
export function writeTape(plan: CompiledGraphExpressionPlan, origins: readonly LiteralOrigin[], symbols: readonly TapeSymbol[], reading: Reading): WrittenTape {
  if (symbols.length > TAPE_LIMITS.symbols) return { ok: false, reason: 'too-many-symbols' };
  const code: unknown[][] = [];
  const stack: Slot[] = [];
  let later: LaterPart | null = null;
  let literal = 0;
  const push = (...instruction: unknown[]) => { code.push(instruction); return code.length - 1; };
  const laterPush = (name: string, part: LaterPart, operands: readonly Slot[]) => {
    later ??= part;
    return push(name, ...operands.map((operand) => operand.at));
  };

  for (const instruction of plan.instructions) {
    if (instruction.kind === 'literal') {
      const origin = origins[literal];
      literal += 1;
      if (!origin) return { ok: false, reason: 'literal-count' };
      const value = instruction.value;
      if (origin.kind === 'decimal') {
        if (!Object.is(Number(origin.text), value) && !(value === 0 && Number(origin.text) === 0)) return { ok: false, reason: 'literal-value' };
        const exact = decimalIsExactly(origin.text, value);
        stack.push({ at: push('number', reading === 'typescript' ? exactDecimal(value) : origin.text), point: value, exact });
        continue;
      }
      if (reading === 'typescript') {
        stack.push({ at: push('number', exactDecimal(value)), point: value, exact: false });
      } else if (origin.name === 'golden') {
        // (1 + √5) / 2, from the kernel's own operations.
        const sum = push('add', push('number', '1'), push('sqrt', push('number', '5')));
        stack.push({ at: push('div', sum, push('number', '2')), point: value, exact: false });
      } else {
        stack.push({ at: push('constant', origin.name), point: value, exact: false });
      }
      continue;
    }
    if (instruction.kind === 'symbol') {
      const index = symbols.findIndex((symbol) => symbol.name === instruction.symbol);
      if (index < 0) return { ok: false, reason: `symbol-${instruction.symbol}` };
      stack.push({ at: push('symbol', index), point: null, exact: false });
      continue;
    }
    if (stack.length < instruction.arity || instruction.arity < 1) return { ok: false, reason: 'plan-shape' };
    const args = stack.splice(stack.length - instruction.arity, instruction.arity);
    const operator = instruction.operator;
    const [a, b] = args as [Slot, Slot | undefined];
    const unary = UNARY.get(operator);
    const folded = FOLDED.get(operator);
    const binary = BINARY.get(operator);
    const laterName = LATER.get(operator);
    if (unary && args.length === 1) {
      const step = STEPS.get(operator);
      const point = step && a.point !== null ? step(a.point) : null;
      stack.push({ at: push(unary, a.at), point, exact: a.exact && point !== null });
    } else if (folded) {
      let at = a.at;
      for (const operand of args.slice(1)) at = push(folded, at, operand.at);
      const points = args.map((operand) => operand.point);
      const decided = (operator === 'Max' || operator === 'Min') && points.every((point) => point !== null);
      const point = args.length === 1 ? a.point : decided ? (operator === 'Max' ? Math.max : Math.min)(...(points as number[])) : null;
      stack.push({ at, point, exact: point !== null && args.every((operand) => operand.exact) });
    } else if (binary && b) {
      stack.push({ at: push(binary, a.at, b.at), point: null, exact: false });
    } else if (operator === 'Power' && b) {
      const whole = b.point !== null && Number.isInteger(b.point) && (reading === 'typescript' || b.exact);
      if (whole && !Number.isSafeInteger(b.point)) return { ok: false, reason: 'exponent-size' };
      stack.push({ at: whole ? push('pown', a.at, b.point) : laterPush('pow', 'K2', args), point: null, exact: false });
    } else if (laterName) {
      stack.push({ at: laterPush(laterName[0], laterName[1], args), point: null, exact: false });
    } else {
      return { ok: false, reason: `operator-${operator}` };
    }
  }
  if (stack.length !== 1 || literal !== origins.length) return { ok: false, reason: 'plan-shape' };
  if (code.length > TAPE_LIMITS.instructions) return { ok: false, reason: 'too-long' };
  const text = JSON.stringify({ contract: 'rezanova-graph/tape', version: 1, symbols, code, result: stack[0]!.at });
  return { ok: true, text, instructions: code.length, later };
}
