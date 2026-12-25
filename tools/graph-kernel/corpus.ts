// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// GRAPH-KERNEL1 K1, gate G7a: the corpus of the parity harness (specification §4, G7).
//
//   vite-node tools/graph-kernel/corpus.ts            writes crates/rezanova-graph/tests/vectors/corpus/k1-corpus.json
//   vite-node tools/graph-kernel/corpus.ts --check    fails if the file in the repository is not what this writes
//
// Two Rust tests pin what the kernel answers on this file. When it is written again, both pins follow in the same
// change: crates/rezanova-graph/tests/vectors/corpus/expected.txt (the sorted counts) and
// crates/rezanova-graph-wasm/tests/corpus-digest.txt (every answer through the boundary).
//
// The corpus holds every formula of the repository that Graphing reads, each as the kernel's tape in both readings
// (tools/graph-kernel/tape-writer.ts), a fixed set of boxes, and what today's TypeScript evaluator answers on each
// box. TypeScript's kernel is frozen, so its answers are recorded once and only checked afterwards; the comparison
// itself is done in Rust, where the exact referee lives (crates/rezanova-graph/tests/corpus.rs).
//
// Where the formulas come from:
//   1. the examples gallery (src/app/graphing/graph-examples.ts), each row through the app's own classifier;
//   2. the baseline workload documents (src/lib/graphing/contracts/workloads.ts);
//   3. Graphing's tests: every string literal that has a relation sign, a LaTeX command or a power, is not a
//      sentence, and that the classifier accepts; and every MathJSON literal written as an array;
//   4. generated expressions over K1's operators, from a fixed seed, weighted toward the edges of the range;
//   5. named expressions and list tapes written for K1 (today's engine has no lists).
// A formula with an operator of a later part of the kernel is kept as a refusal case: its tape must be refused
// with that part's name.
//
// The check of the tape writer: at the point boxes the corpus also records the formula's exact value, computed
// from the MathJSON itself by tools/graph-kernel/exact-point.ts, which shares nothing with the writer. The Rust
// test requires the exact referee's result on the written tape to be that number.
import { readFileSync, readdirSync, statSync, writeFileSync } from 'node:fs';
import { dirname, join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { GRAPH_EXAMPLES } from '../../src/app/graphing/graph-examples';
import { GRAPH_PRE_THREE_BASELINE_WORKLOAD_V1, GRAPH_PRE_THREE_BASELINE_WORKLOAD_V2 } from '../../src/lib/graphing/contracts/workloads';
import { compileGraphExpression, createGraphIntervalEvaluator } from '../../src/lib/graphing/evaluator';
import type { GraphIntervalEnvironment } from '../../src/lib/graphing/evaluator';
import { GRAPH_EXPRESSION_OPERATOR_ARITY, classifyGraphSource } from '../../src/lib/graphing/parser';
import { graphNodeOperands, graphNodeOperator, graphSymbolName } from '../../src/lib/graphing/parser/structure';
import { exactAtPoint, pointText } from './exact-point';
import { type LaterPart, type TapeSymbol, literalOrigins, writeTape } from './tape-writer';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
const CORPUS = join(root, 'crates/rezanova-graph/tests/vectors/corpus/k1-corpus.json');

type Expression = { mathJson: unknown; freeSymbols: string[] };
type View = [number, number, number, number];
type Found = { expression: Expression; sources: Set<string>; view: View | null };

const CONSTANT_NAMES = new Set(['ExponentialE', 'GoldenRatio', 'Pi']);
/** The variables of a picture are boxes; every other symbol is a parameter (a slider). */
const BOX_SYMBOLS = new Set(['x', 'y', 't', 'theta']);
const SEED = 20261210;
const GENERATED = 400;

// ---- collecting -----------------------------------------------------------------------------------------------

const found = new Map<string, Found>();
const skipped = new Map<string, number>();
const skip = (reason: string) => skipped.set(reason, (skipped.get(reason) ?? 0) + 1);

function add(expression: Expression, source: string, view: View | null = null) {
  const freeSymbols = [...expression.freeSymbols].sort();
  const key = JSON.stringify([expression.mathJson, freeSymbols]);
  const entry = found.get(key) ?? { expression: { mathJson: expression.mathJson, freeSymbols }, sources: new Set<string>(), view };
  entry.sources.add(source);
  entry.view ??= view;
  found.set(key, entry);
}

const isExpression = (value: unknown): value is Expression =>
  value !== null && typeof value === 'object' && !Array.isArray(value) && 'mathJson' in value
  && Array.isArray((value as { freeSymbols?: unknown }).freeSymbols);

/** Every expression inside a classified row or a document, and the difference of each pair `left`, `right`, as the implicit sampler forms it. */
function collect(value: unknown, source: string, view: View | null) {
  const pending: unknown[] = [value];
  while (pending.length > 0) {
    const current = pending.pop();
    if (current === null || typeof current !== 'object') continue;
    if (isExpression(current)) {
      add(current, source, view);
      continue;
    }
    if (Array.isArray(current)) {
      pending.push(...current);
      continue;
    }
    const record = current as Record<string, unknown>;
    if (isExpression(record.left) && isExpression(record.right)) {
      const swapped = record.operator === '>' || record.operator === '>=';
      const [a, b] = swapped ? [record.right, record.left] : [record.left, record.right];
      add({ mathJson: ['Add', a.mathJson, ['Negate', b.mathJson]], freeSymbols: [...new Set([...a.freeSymbols, ...b.freeSymbols])] }, `${source} (difference)`, view);
    }
    pending.push(...Object.values(record));
  }
}

function classify(latex: string, source: string, view: View | null) {
  const classified = classifyGraphSource({ sourceKind: 'mathlive-latex', sourceLatex: latex, sourceRevision: 1 });
  if (!classified.ok) return false;
  collect(classified, source, view);
  return true;
}

/** The free symbols of a MathJSON literal: its symbols that are not named constants. */
function symbolsOf(mathJson: unknown): string[] {
  const symbols = new Set<string>();
  const pending: unknown[] = [mathJson];
  while (pending.length > 0) {
    const node = pending.pop();
    if (graphNodeOperator(node)) pending.push(...graphNodeOperands(node));
    else {
      const symbol = typeof node === 'string' ? graphSymbolName(node) : null;
      if (symbol && !CONSTANT_NAMES.has(symbol)) symbols.add(symbol);
    }
  }
  return [...symbols].sort();
}

function walk(directory: string, files: string[] = []) {
  for (const name of readdirSync(directory).sort()) {
    const path = join(directory, name);
    if (statSync(path).isDirectory()) walk(path, files);
    else if (/\.test\.tsx?$/u.test(name)) files.push(path);
  }
  return files;
}

/** Undo TypeScript's string escapes: '\\frac' in the source is \frac in the value. */
function unescape(raw: string) {
  return raw.replace(/\\(u\{[0-9a-fA-F]+\}|u[0-9a-fA-F]{4}|.)/gu, (_, escape: string) => {
    if (escape.startsWith('u{')) return String.fromCodePoint(parseInt(escape.slice(2, -1), 16));
    if (escape.startsWith('u') && escape.length === 5) return String.fromCharCode(parseInt(escape.slice(1), 16));
    return ({ n: '\n', t: '\t', r: '\r' } as Record<string, string>)[escape] ?? escape;
  });
}

const LITERAL = /(String\.raw)?(?:'((?:[^'\\\n]|\\.)*)'|"((?:[^"\\\n]|\\.)*)"|`([^`$\n]*)`)/gu;
const FORMULA_SIGN = /[=<>^\\]/u;
const SENTENCE = /[A-Za-z]{4,} [A-Za-z]{3,}/u;

/** The array literal that starts at `start` (an opening bracket), as JSON text, or null when it is not plain data. */
function arrayLiteral(text: string, start: number): string | null {
  let depth = 0;
  let out = '';
  for (let index = start; index < text.length && index < start + 4000; index += 1) {
    const character = text[index]!;
    if (character === "'" || character === '"') {
      const end = text.indexOf(character, index + 1);
      if (end < 0) return null;
      const inner = text.slice(index + 1, end);
      if (/[\\"'\n]/u.test(inner)) return null;
      out += `"${inner}"`;
      index = end;
    } else if (character === '[') {
      depth += 1;
      out += character;
    } else if (character === ']') {
      depth -= 1;
      out += character;
      if (depth === 0) return out.replace(/,(\s*\])/gu, '$1');
    } else if (/[\s,\d.eE+-]/u.test(character)) {
      out += character;
    } else {
      return null;
    }
  }
  return null;
}

function mineTests() {
  const files = [...walk(join(root, 'src/lib/graphing')), ...walk(join(root, 'src/app/graphing'))];
  for (const file of files) {
    const text = readFileSync(file, 'utf8');
    const source = relative(root, file);
    for (const match of text.matchAll(LITERAL)) {
      const raw = match[4] ?? '';
      const value = (match[1] && match[4] !== undefined ? raw : unescape(match[2] ?? match[3] ?? raw)).trim();
      if (value.length === 0 || value.length > 300 || !FORMULA_SIGN.test(value) || SENTENCE.test(value)) continue;
      if (!classify(value, source, null)) skip('test string that the classifier does not accept');
    }
    for (const match of text.matchAll(/\['([A-Z][A-Za-z]*)'/gu)) {
      if (!GRAPH_EXPRESSION_OPERATOR_ARITY.has(match[1]!)) continue;
      // Only the outermost array of a literal: one that does not sit inside another array.
      const before = text.slice(Math.max(0, match.index - 2), match.index).trimEnd();
      if (before.endsWith(',') || before.endsWith('[')) continue;
      const json = arrayLiteral(text, match.index);
      if (json === null) { skip('MathJSON literal that is not plain data'); continue; }
      let mathJson: unknown;
      try { mathJson = JSON.parse(json); } catch { skip('MathJSON literal that is not plain data'); continue; }
      const freeSymbols = symbolsOf(mathJson);
      // A capitalised name in a symbol's place is a list of operator names or a constant of another kind, not a formula.
      if (freeSymbols.some((symbol) => /^\p{Lu}/u.test(symbol))) { skip('MathJSON literal with a capitalised name as a symbol'); continue; }
      add({ mathJson, freeSymbols }, source);
    }
  }
  return files.length;
}

// ---- generated and named expressions --------------------------------------------------------------------------

/** mulberry32: a small generator with a fixed sequence for a seed. */
function generator(seed: number) {
  let state = seed >>> 0;
  return () => {
    state = (state + 0x6d2b79f5) >>> 0;
    let t = state;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

// The last one is a whole number above 2^53 that is not a double: MathJSON writes such a number as text.
const EDGE_NUMBERS: unknown[] = [0, 1, -1, 2, 3, 10, 0.5, 0.1, 0.3, -0.7, 1e-5, 123456.789, 1e300, -1e300, 1e-300, 1.7976931348623157e308, 5e-324, 2.2250738585072014e-308, 0.3333333333333333, { num: '9007199254740993' }];
const GENERATED_UNARY = ['Negate', 'Sqrt', 'Abs', 'Floor', 'Ceil', 'Round', 'Sign'];
const GENERATED_BINARY = ['Add', 'Multiply', 'Divide', 'Min', 'Max', 'Mod'];

function generatedExpression(random: () => number, depth: number): unknown {
  const pick = <T>(items: readonly T[]) => items[Math.floor(random() * items.length)]!;
  if (depth === 0 || random() < 0.22) {
    const leaf = random();
    if (leaf < 0.4) return 'x';
    if (leaf < 0.6) return 'y';
    if (leaf < 0.7) return 'a';
    if (leaf < 0.75) return random() < 0.5 ? 'Pi' : 'ExponentialE';
    return random() < 0.5 ? pick(EDGE_NUMBERS) : Number((random() * 20 - 10).toFixed(Math.floor(random() * 4)));
  }
  const kind = random();
  if (kind < 0.3) return [pick(GENERATED_UNARY), generatedExpression(random, depth - 1)];
  if (kind < 0.45) return ['Power', generatedExpression(random, depth - 1), Math.floor(random() * 10) - 3];
  if (kind < 0.55) return [random() < 0.5 ? 'Add' : 'Multiply', generatedExpression(random, depth - 1), generatedExpression(random, depth - 1), generatedExpression(random, depth - 1)];
  return [pick(GENERATED_BINARY), generatedExpression(random, depth - 1), generatedExpression(random, depth - 1)];
}

/** Named expressions: every operator of K1 at least once, and the cases the results report explains. */
const NAMED: Array<[string, unknown]> = [
  ['pi minus x', ['Add', 'Pi', ['Negate', 'x']]],
  ['a tenth of x', ['Multiply', 0.1, 'x']],
  ['cube', ['Power', 'x', 3]],
  ['cubic', ['Add', ['Power', 'x', 3], ['Negate', ['Multiply', 3, 'x']], ['Negate', 'y']]],
  ['reciprocal', ['Divide', 1, 'x']],
  ['quotient of the variable by itself', ['Divide', 'x', 'x']],
  ['negative power', ['Power', 'x', -2]],
  ['zeroth power', ['Power', 'x', 0]],
  ['power with a negated exponent', ['Power', 'x', ['Negate', 2]]],
  ['power whose exponent is the absolute value of a number', ['Power', 'x', ['Abs', -3]]],
  ['power whose exponent is a floor', ['Power', 'x', ['Floor', 2.5]]],
  ['power that is not whole', ['Power', 'x', 0.5]],
  ['power with the variable as exponent', ['Power', 2, 'x']],
  ['power whose exponent is a sum', ['Power', 'x', ['Add', 1, 1]]],
  ['root of a shifted variable', ['Sqrt', ['Add', 'x', -3]]],
  ['minimum with a root that is missing on a part', ['Min', 'x', ['Add', 10, ['Sqrt', ['Add', 'x', -3]]]]],
  ['ring', ['Max', ['Add', ['Sqrt', ['Add', ['Power', 'x', 2], ['Power', 'y', 2]]], -1], ['Add', 0.5, ['Negate', ['Sqrt', ['Add', ['Power', 'x', 2], ['Power', 'y', 2]]]]]]],
  ['absolute value', ['Abs', ['Add', 'x', ['Negate', 'y']]]],
  ['sign', ['Sign', ['Multiply', 'x', 'y']]],
  ['floor', ['Floor', 'x']],
  ['ceiling', ['Ceil', ['Multiply', 0.5, 'x']]],
  ['rounding', ['Round', ['Multiply', 2.5, 'x']]],
  ['remainder by a number', ['Mod', 'x', 2]],
  ['remainder by a tenth', ['Mod', 'x', 0.1]],
  ['remainder by the other variable', ['Mod', 'x', 'y']],
  ['sawtooth', ['Add', 'x', ['Negate', ['Floor', 'x']]]],
  ['rational function', ['Divide', ['Add', ['Power', 'x', 2], -1], ['Add', ['Power', 'x', 2], 1]]],
  ['line with a slider', ['Add', ['Multiply', 'a', 'x'], 'b']],
  ['golden ratio times x', ['Multiply', 'GoldenRatio', 'x']],
  ['e squared times x', ['Multiply', ['Power', 'ExponentialE', 2], 'x']],
  ['large power', ['Power', 'x', 40]],
  ['overflow', ['Multiply', 1e300, ['Power', 'x', 9]]],
];

/** List tapes written for K1: today's engine has no lists, so these have no TypeScript side. */
const LIST_TAPES: Array<[string, TapeSymbol[], unknown[][], number]> = [
  ['a list of numbers times x', [{ name: 'x', kind: 'box' }], [['numbers', ['1', '2', '3']], ['symbol', 0], ['mul', 0, 1]], 2],
  ['a range in steps of a tenth, times x, plus y', [{ name: 'x', kind: 'box' }, { name: 'y', kind: 'box' }],
    [['number', '0'], ['number', '0.1'], ['number', '1'], ['range', 0, 1, 2], ['symbol', 0], ['mul', 3, 4], ['symbol', 1], ['add', 5, 6]], 7],
  ['a list of expressions and its length', [{ name: 'x', kind: 'box' }],
    [['symbol', 0], ['pown', 0, 2], ['sqrt', 0], ['list', [0, 1, 2]], ['length', 3], ['mul', 3, 4]], 5],
  ['the element at a slider', [{ name: 'x', kind: 'box' }, { name: 'n', kind: 'parameter' }],
    [['numbers', ['10', '20', '30']], ['symbol', 1], ['index', 0, 1], ['symbol', 0], ['add', 2, 3]], 4],
  ['two lists of unequal length', [{ name: 'x', kind: 'box' }, { name: 'y', kind: 'box' }],
    [['numbers', ['1', '2', '3', '4']], ['symbol', 0], ['symbol', 1], ['list', [1, 2]], ['min', 0, 3]], 4],
];

// ---- boxes ----------------------------------------------------------------------------------------------------

const STANDARD: View = [-10, 10, -10, 10];
const PANNED: View = [-7.3, 12.9, -4.1, 6.7];
const POINTS: Array<[number, number]> = [[3, 2], [-2, 0.5], [0, 0], [1, 1], [0.1, -0.3], [-3, 3]];
const PARAMETER_VALUES = [1, 0.3, -2.5];

/** A view whole, then four cells at each of three depths: at the middle, beside it, inside, and at a corner. */
function boxesOf(view: View): View[] {
  const [x0, x1, y0, y1] = view;
  const boxes: View[] = [view];
  for (const n of [8, 64, 512]) {
    for (const [i, j] of [[n / 2, n / 2], [n / 2 - 1, n / 2 - 1], [Math.floor(0.3 * n), Math.floor(0.7 * n)], [n - 1, 0]] as Array<[number, number]>) {
      const at = (lo: number, hi: number, k: number) => lo + (hi - lo) * (k / n);
      boxes.push([at(x0, x1, i), at(x0, x1, i + 1), at(y0, y1, j), at(y0, y1, j + 1)]);
    }
  }
  return boxes;
}

const SHARED_BOXES: View[] = [...boxesOf(STANDARD), ...boxesOf(PANNED), ...POINTS.map(([x, y]): View => [x, x, y, y])];

const bitsView = new DataView(new ArrayBuffer(8));
const bits = (value: number) => {
  bitsView.setFloat64(0, value);
  return bitsView.getBigUint64(0).toString(16).padStart(16, '0');
};
const boxText = (box: View) => box.map(bits).join(' ');

/** x and t take a box's first range, y and theta its second. */
const rangeOf = (symbol: string, box: View) => (symbol === 'x' || symbol === 't' ? { lo: box[0], hi: box[1] } : { lo: box[2], hi: box[3] });

// ---- writing --------------------------------------------------------------------------------------------------

type Case = {
  id: string; sources: string[]; mathJson: string; symbols: TapeSymbol[];
  typescript: string; true: string; later: { typescript: LaterPart | null; true: LaterPart | null };
  boxes: string[]; results: string[]; points: { typescript: string[]; true: string[] };
};

function build() {
  for (const example of GRAPH_EXAMPLES) {
    const view: View | null = example.viewport ? [example.viewport.xMin, example.viewport.xMax, example.viewport.yMin, example.viewport.yMax] : null;
    for (const latex of example.latex) {
      if (!classify(latex, `gallery: ${example.id}`, view)) skip('gallery row that the classifier does not accept');
    }
  }
  collect(GRAPH_PRE_THREE_BASELINE_WORKLOAD_V1, 'baseline workload', null);
  collect(GRAPH_PRE_THREE_BASELINE_WORKLOAD_V2, 'baseline workload', null);
  const testFiles = mineTests();
  for (const [name, mathJson] of NAMED) add({ mathJson, freeSymbols: symbolsOf(mathJson) }, `named: ${name}`);
  const random = generator(SEED);
  for (let index = 0; index < GENERATED; index += 1) {
    const mathJson = generatedExpression(random, 4);
    add({ mathJson, freeSymbols: symbolsOf(mathJson) }, 'generated');
  }

  const cases: Case[] = [];
  const keys = [...found.keys()].sort();
  for (const key of keys) {
    const { expression, sources, view } = found.get(key)!;
    const compiled = compileGraphExpression({ planId: 'corpus', sourceRevision: 0, expression: expression as never });
    if (!compiled.ok) { skip(`TypeScript does not compile it (${compiled.stopReason.code})`); continue; }
    const origins = literalOrigins(expression.mathJson);
    if (origins === null) { skip('a number that is not a plain decimal'); continue; }
    const symbols: TapeSymbol[] = compiled.plan.requiredSymbols.map((name) => ({ name, kind: BOX_SYMBOLS.has(name) ? 'box' : 'parameter' }));
    const typescript = writeTape(compiled.plan, origins, symbols, 'typescript');
    const trueReading = writeTape(compiled.plan, origins, symbols, 'true');
    // Every formula that TypeScript compiles is written, as a tape of K1 or as a refusal for a later part: nothing is set aside quietly.
    if (!typescript.ok || !trueReading.ok) throw new Error(`not written as a tape (${typescript.ok ? (trueReading as { reason: string }).reason : typescript.reason}): ${JSON.stringify(expression.mathJson)}`);
    // A formula that the exact check can evaluate has only K1's operators: its tape must not be a refusal.
    const probe = exactAtPoint(expression.mathJson, new Map(symbols.map((symbol) => [symbol.name, 1.5])), true);
    if (probe !== null && typescript.later !== null) throw new Error(`a formula of K1's operators was written as a refusal: ${JSON.stringify(expression.mathJson)}`);
    // A formula without a variable is one number: one box says everything. Otherwise the shared boxes, then the
    // boxes of the gallery example's own view when it has one.
    const hasBox = symbols.some((symbol) => symbol.kind === 'box');
    const own = view && hasBox ? boxesOf(view) : [];
    const boxes = hasBox ? [...SHARED_BOXES, ...own] : [SHARED_BOXES[0]!];
    const results: string[] = [];
    const points = { typescript: [] as string[], true: [] as string[] };
    if (typescript.later === null) {
      const evaluator = createGraphIntervalEvaluator(compiled.plan);
      const parameters = symbols.some((symbol) => symbol.kind === 'parameter') ? PARAMETER_VALUES : [0];
      for (const parameter of parameters) {
        for (const box of boxes) {
          const environment: Record<string, number | { lo: number; hi: number }> = {};
          for (const symbol of symbols) environment[symbol.name] = symbol.kind === 'box' ? rangeOf(symbol.name, box) : parameter;
          const answer = evaluator.evaluate(environment as GraphIntervalEnvironment);
          results.push(answer.defined === 0 ? 'nowhere' : `${bits(answer.lo)} ${bits(answer.hi)} ${answer.defined}${answer.continuous ? 1 : 0}${answer.smooth ? 1 : 0}`);
        }
        // The exact value at each point box (the last of the shared boxes), or at the one box of a formula without a variable.
        for (const box of hasBox ? SHARED_BOXES.slice(-POINTS.length) : boxes) {
          const values = new Map(symbols.map((symbol) => [symbol.name, symbol.kind === 'box' ? rangeOf(symbol.name, box).lo : parameter]));
          points.typescript.push(pointText(exactAtPoint(expression.mathJson, values, true)));
          points.true.push(pointText(trueReading.later === null ? exactAtPoint(expression.mathJson, values, false) : null));
        }
      }
    }
    cases.push({
      id: '', sources: [...sources].sort(), mathJson: JSON.stringify(expression.mathJson), symbols,
      typescript: typescript.text, true: trueReading.text, later: { typescript: typescript.later, true: trueReading.later },
      boxes: own.map(boxText), results, points,
    });
  }
  cases.forEach((entry, index) => { entry.id = `c${String(index + 1).padStart(4, '0')}`; });

  const lists = LIST_TAPES.map(([name, symbols, code, result], index) => ({
    id: `l${index + 1}`, name, symbols,
    tape: JSON.stringify({ contract: 'rezanova-graph/tape', version: 1, symbols, code, result }),
  }));
  const counts = {
    cases: cases.length,
    evaluated: cases.filter((entry) => entry.later.typescript === null).length,
    refusals: cases.filter((entry) => entry.later.typescript !== null).length,
    results: cases.reduce((sum, entry) => sum + entry.results.length, 0),
    testFiles,
    skipped: Object.fromEntries([...skipped.entries()].sort()),
  };
  const head = {
    contract: 'rezanova-graph/corpus', version: 1, seed: SEED, counts,
    parameters: PARAMETER_VALUES.map(bits),
    pointBoxes: POINTS.length,
    boxes: SHARED_BOXES.map(boxText),
  };
  const text = `${JSON.stringify(head, null, 1).slice(0, -2)},\n "lists": [\n${lists.map((entry) => `  ${JSON.stringify(entry)}`).join(',\n')}\n ],\n "cases": [\n${cases.map((entry) => `  ${JSON.stringify(entry)}`).join(',\n')}\n ]\n}\n`;
  return { text, counts };
}

const { text, counts } = build();
if (process.argv.includes('--check')) {
  if (readFileSync(CORPUS, 'utf8') !== text) {
    console.error(`${relative(root, CORPUS)} is not what tools/graph-kernel/corpus.ts writes: a formula, the evaluator or the writer changed. Run it without --check and review the difference.`);
    process.exit(1);
  }
  console.log(`corpus current: ${counts.cases} cases (${counts.evaluated} evaluated, ${counts.refusals} refusals), ${counts.results} recorded answers`);
} else {
  writeFileSync(CORPUS, text);
  console.log(JSON.stringify(counts, null, 1));
}
