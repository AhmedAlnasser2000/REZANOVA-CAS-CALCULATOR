// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// GRAPH-KERNEL1 K1, gate G10: the short run (specification G10).
//
//   vite-node tools/graph-kernel/short-run.ts -- --module <kernel.wasm> [--label <text>] [--json <file>] [--dump <folder>]
//
// Times the kernel's WebAssembly module and today's TypeScript evaluator on the same formulas and cells, in Node,
// in one process. It is a short run: a few repetitions after a warm-up, the median and the spread of each figure.
// It shows where time goes and whether a fast path worked. The long run, by the method of Barrett et al. (2017)
// and on three engines, is K6's.
//
// The formulas come from the corpus file (the gallery's formulas with their tapes) and from six small cases
// written here. The kernel evaluates the tape of the true reading (numbers as typed), which is what the app will
// give it; TypeScript evaluates its own plan of the same formula. The two take turns, repetition by repetition.
// Nothing here is part of the app. With `--dump`, each workload's tapes and batches are also written to a folder, so
// that the same work can be given to the kernel outside WebAssembly (a profiler reads a native program).
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { compileGraphExpression, createGraphIntervalEvaluator } from '../../src/lib/graphing/evaluator';
import type { GraphIntervalEnvironment } from '../../src/lib/graphing/evaluator';
import { type TapeSymbol, literalOrigins, writeTape } from './tape-writer';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
const args = process.argv.slice(2).filter((arg) => arg !== '--');
const option = (name: string) => { const at = args.indexOf(name); return at < 0 ? undefined : args[at + 1]; };
const modulePath = option('--module');
if (!modulePath) throw new Error('--module <kernel.wasm> is needed');
const label = option('--label') ?? modulePath;

// ---- the kernel's module ------------------------------------------------------------------------------------

type Exports = {
  memory: WebAssembly.Memory;
  rg_alloc(length: number): number; rg_free(pointer: number, length: number): void;
  rg_load(pointer: number, length: number): number; rg_release(handle: number): number;
  rg_evaluate(handle: number, pointer: number, length: number): number;
  rg_out_ptr(): number; rg_out_len(): number;
};
const kernel = new WebAssembly.Instance(new WebAssembly.Module(readFileSync(modulePath)), {}).exports as unknown as Exports;
const withBytes = (bytes: Uint8Array, call: (pointer: number, length: number) => number) => {
  const pointer = kernel.rg_alloc(bytes.length);
  new Uint8Array(kernel.memory.buffer, pointer, bytes.length).set(bytes);
  const status = call(pointer, bytes.length);
  kernel.rg_free(pointer, bytes.length);
  return status;
};
const output = () => new DataView(kernel.memory.buffer, kernel.rg_out_ptr(), kernel.rg_out_len());
const load = (tape: string) => {
  const status = withBytes(new TextEncoder().encode(tape), (pointer, length) => kernel.rg_load(pointer, length));
  if (status !== 0) throw new Error(`the kernel refuses a tape of the short run (status ${status}): ${tape.slice(0, 120)}`);
  return output().getUint32(0, true);
};

// ---- formulas and cells -------------------------------------------------------------------------------------

type Cell = [number, number, number, number];
type Formula = {
  name: string;
  symbols: TapeSymbol[];
  tape: string;
  typescript: ReturnType<typeof createGraphIntervalEvaluator> | null;
};

const BOX_SYMBOLS = new Set(['x', 'y', 't', 'theta']);
const firstRange = (name: string) => name === 'x' || name === 't';

function formulaOf(name: string, mathJson: unknown, freeSymbols: string[]): Formula {
  const compiled = compileGraphExpression({ planId: 'short-run', sourceRevision: 0, expression: { mathJson, freeSymbols } as never });
  if (!compiled.ok) throw new Error(`TypeScript does not compile ${name}`);
  const origins = literalOrigins(mathJson);
  if (origins === null) throw new Error(`${name} has a number that is not a plain decimal`);
  const symbols: TapeSymbol[] = compiled.plan.requiredSymbols.map((symbol) => ({ name: symbol, kind: BOX_SYMBOLS.has(symbol) ? 'box' : 'parameter' }));
  const written = writeTape(compiled.plan, origins, symbols, 'true');
  if (!written.ok || written.later !== null) throw new Error(`${name} is not a tape of K1`);
  return { name, symbols, tape: written.text, typescript: createGraphIntervalEvaluator(compiled.plan) };
}

const corpus = JSON.parse(readFileSync(join(root, 'crates/rezanova-graph/tests/vectors/corpus/k1-corpus.json'), 'utf8')) as {
  cases: { id: string; sources: string[]; mathJson: string; symbols: TapeSymbol[]; later: { true: string | null } }[];
  lists: { name: string; symbols: TapeSymbol[]; tape: string }[];
};
const gallery = corpus.cases.filter((entry) => entry.later.true === null && entry.sources.some((source) => source.startsWith('gallery')));
const boxesOf = (entry: { symbols: TapeSymbol[] }) => entry.symbols.filter((symbol) => symbol.kind === 'box').map((symbol) => symbol.name).join();
const fromCorpus = (entry: (typeof gallery)[number]) => formulaOf(entry.id, JSON.parse(entry.mathJson), entry.symbols.map((symbol) => symbol.name));
const implicit = gallery.filter((entry) => boxesOf(entry) === 'x,y' && entry.symbols.length === 2).map(fromCorpus);
const explicit = gallery.filter((entry) => boxesOf(entry) === 'x' && entry.symbols.length === 1).map(fromCorpus);
const sliders = gallery.filter((entry) => boxesOf(entry) === 'x' && entry.symbols.length > 1).map(fromCorpus);
const lists: Formula[] = corpus.lists.map((list) => ({ name: list.name, symbols: list.symbols, tape: list.tape, typescript: null }));

/** A view cut into `n × n` cells. */
function grid(view: Cell, n: number): Cell[] {
  const cells: Cell[] = [];
  const at = (lo: number, hi: number, k: number) => lo + ((hi - lo) * k) / n;
  for (let i = 0; i < n; i += 1) for (let j = 0; j < n; j += 1) cells.push([at(view[0], view[1], i), at(view[0], view[1], i + 1), at(view[2], view[3], j), at(view[2], view[3], j + 1)]);
  return cells;
}
const ROUND: Cell = [-10, 10, -10, 10];
const PANNED: Cell = [-7.3, 12.9, -4.1, 6.7];
const points = (view: Cell, n: number): Cell[] => Array.from({ length: n }, (_, k) => { const x = view[0] + ((view[1] - view[0]) * (k + 0.5)) / n; return [x, x, 0, 0] as Cell; });
/** The four quarters of a cell. */
const quarters = ([a, b, c, d]: Cell): Cell[] => { const [m, n] = [(a + b) / 2, (c + d) / 2]; return [[a, m, c, n], [m, b, c, n], [a, m, n, d], [m, b, n, d]]; };

// ---- evaluating ---------------------------------------------------------------------------------------------

function batchOf(formula: Formula, cells: Cell[], parameter: number, flags = 0): Uint8Array {
  const boxes = formula.symbols.filter((symbol) => symbol.kind === 'box');
  const parameters = formula.symbols.length - boxes.length;
  const view = new DataView(new ArrayBuffer(8 + 8 * (parameters + 2 * boxes.length * cells.length)));
  view.setUint32(0, flags, true);
  view.setUint32(4, cells.length, true);
  let at = 8;
  for (let k = 0; k < parameters; k += 1) { view.setFloat64(at, parameter, true); at += 8; }
  for (const cell of cells) for (const box of boxes) { const first = firstRange(box.name) ? 0 : 2; view.setFloat64(at, cell[first]!, true); view.setFloat64(at + 8, cell[first + 1]!, true); at += 16; }
  return new Uint8Array(view.buffer);
}
const evaluate = (handle: number, batch: Uint8Array) => {
  const status = withBytes(batch, (pointer, length) => kernel.rg_evaluate(handle, pointer, length));
  if (status !== 0) throw new Error(`the kernel refuses a batch of the short run (status ${status})`);
};
function typescriptOn(formula: Formula, cells: Cell[], parameter: number): number {
  let sink = 0;
  const environment: Record<string, number | { lo: number; hi: number }> = {};
  for (const cell of cells) {
    for (const symbol of formula.symbols) environment[symbol.name] = symbol.kind === 'box' ? (firstRange(symbol.name) ? { lo: cell[0], hi: cell[1] } : { lo: cell[2], hi: cell[3] }) : parameter;
    const answer = formula.typescript!.evaluate(environment as GraphIntervalEnvironment);
    sink += answer.defined;
  }
  return sink;
}

// ---- timing -------------------------------------------------------------------------------------------------

const WARM_UP = 15;
const REPETITIONS = 25;
type Figure = { median: number; least: number; most: number };
const figure = (times: number[], units: number): Figure => {
  const sorted = [...times].sort((a, b) => a - b).map((time) => (time * 1e6) / units);
  return { median: sorted[Math.floor(sorted.length / 2)]!, least: sorted[0]!, most: sorted[sorted.length - 1]! };
};
/** Nanoseconds per unit for each of the named ways, which take turns repetition by repetition. */
function time(units: number, ways: Record<string, () => void>): Record<string, Figure> {
  const names = Object.keys(ways);
  const times: Record<string, number[]> = Object.fromEntries(names.map((name) => [name, []]));
  for (let repetition = 0; repetition < WARM_UP + REPETITIONS; repetition += 1) {
    for (const name of names) {
      const start = performance.now();
      ways[name]!();
      if (repetition >= WARM_UP) times[name]!.push(performance.now() - start);
    }
  }
  return Object.fromEntries(names.map((name) => [name, figure(times[name]!, units)]));
}

const results: Record<string, Record<string, Figure>> = {};
const dump = option('--dump');
if (dump) mkdirSync(dump, { recursive: true });
function workload(name: string, formulas: Formula[], cells: Cell[], parameter = 1) {
  const loaded = formulas.map((formula) => ({ formula, handle: load(formula.tape), batch: batchOf(formula, cells, parameter), single: cells.map((cell) => batchOf(formula, [cell], parameter)) }));
  if (dump) {
    const stem = join(dump, String(Object.keys(results).length).padStart(2, '0'));
    writeFileSync(`${stem}.name`, `${name}\n`);
    loaded.forEach((entry, k) => { writeFileSync(`${stem}-${k}.tape`, entry.formula.tape); writeFileSync(`${stem}-${k}.batch`, entry.batch); });
  }
  const ways: Record<string, () => void> = {
    'kernel, one batch': () => { for (const entry of loaded) evaluate(entry.handle, entry.batch); },
    'kernel, cell by cell': () => { for (const entry of loaded) for (const batch of entry.single) evaluate(entry.handle, batch); },
  };
  if (formulas.every((formula) => formula.typescript !== null)) ways.typescript = () => { for (const entry of loaded) typescriptOn(entry.formula, cells, parameter); };
  results[name] = time(formulas.length * cells.length, ways);
  for (const entry of loaded) kernel.rg_release(entry.handle);
}

workload('implicit curves, round view', implicit, grid(ROUND, 32));
workload('implicit curves, panned view', implicit, grid(PANNED, 32));
workload('explicit curves at points', explicit, points(ROUND, 2048));
workload('a curve with sliders', sliders, grid(ROUND, 32), 0.3);
workload('lists', lists, grid(ROUND, 16));

/** The handles of the shortened tapes in the last answer, one per box (0: none). */
function shortenedHandles(boxes: number): number[] {
  // The answer: the number of boxes and the kind, then for each box its header (the number of elements, the handle
  // of its shortened tape, a note, zero) and 24 bytes per element.
  const answer = output();
  const handles: number[] = [];
  let at = 8;
  for (let k = 0; k < boxes; k += 1) { handles.push(answer.getUint32(at + 4, true)); at += 16 + 24 * answer.getUint32(at, true); }
  return handles;
}

// A sweep of a slider: 16 values a tenth apart, each a call of its own on 256 cells. With shortened tapes, every
// call also makes them (and they are released): a tape shortened for one value of the slider is of no use at the
// next, so in a sweep this is their whole cost.
{
  const cells = grid(ROUND, 16);
  const values = Array.from({ length: 16 }, (_, k) => (k + 1) / 10);
  const loaded = sliders.map((formula) => ({ formula, handle: load(formula.tape) }));
  const sweep = (flags: number) => () => {
    for (const { formula, handle } of loaded) for (const value of values) {
      evaluate(handle, batchOf(formula, cells, value, flags));
      if (flags !== 0) for (const made of shortenedHandles(cells.length)) if (made !== 0) kernel.rg_release(made);
    }
  };
  results['a sweep of a slider'] = time(sliders.length * values.length * cells.length, {
    'kernel, one batch': sweep(0),
    'kernel, shortened tapes': sweep(1),
    typescript: () => { for (const { formula } of loaded) for (const value of values) typescriptOn(formula, cells, value); },
  });
  for (const entry of loaded) kernel.rg_release(entry.handle);
}

// Two levels of cells, with and without shortened tapes: 256 cells, then the four quarters of each.
{
  const cells = grid(ROUND, 16);
  const loaded = implicit.map((formula) => ({ formula, handle: load(formula.tape) }));
  const children = (shortened: boolean) => () => {
    for (const { formula, handle } of loaded) {
      evaluate(handle, batchOf(formula, cells, 1, shortened ? 1 : 0));
      const handles = shortenedHandles(cells.length);
      cells.forEach((cell, k) => evaluate(handles[k] === 0 ? handle : handles[k]!, batchOf(formula, quarters(cell), 1)));
      for (const made of handles) if (made !== 0) kernel.rg_release(made);
    }
  };
  results['two levels of cells'] = time(implicit.length * cells.length * 5, { 'kernel, full tape': children(false), 'kernel, shortened tapes': children(true) });
  for (const entry of loaded) kernel.rg_release(entry.handle);
}

// Six small cases by themselves, on 1,024 cells with round edges and on 1,024 with edges that are not round.
const SMALL: [string, unknown][] = [
  ['a line with doubles, 0.5·x + 2', ['Add', ['Multiply', 0.5, 'x'], 2]],
  ['a line with typed decimals, 0.1·x + 0.3', ['Add', ['Multiply', 0.1, 'x'], 0.3]],
  ['a remainder by a typed decimal, mod(x, 0.1)', ['Mod', 'x', 0.1]],
  ['a step of a line, floor(0.1·x + 0.3)', ['Floor', ['Add', ['Multiply', 0.1, 'x'], 0.3]]],
  ['a small power, x^3', ['Power', 'x', 3]],
  ['a larger power, x^7', ['Power', 'x', 7]],
];
const strip = (view: Cell): Cell[] => Array.from({ length: 1024 }, (_, k) => [view[0] + ((view[1] - view[0]) * k) / 1024, view[0] + ((view[1] - view[0]) * (k + 1)) / 1024, 0, 0] as Cell);
for (const [name, mathJson] of SMALL) {
  workload(`${name}, round edges`, [formulaOf(name, mathJson, ['x'])], strip([-8, 8, 0, 0]));
  workload(`${name}, edges not round`, [formulaOf(name, mathJson, ['x'])], strip([-7.3, 12.9, 0, 0]));
}

// ---- the report of this process -------------------------------------------------------------------------------

const lines = [`short run: ${label} (Node ${process.version}; nanoseconds per cell, median of ${REPETITIONS} repetitions after ${WARM_UP}, with the least and the most)`];
for (const [name, ways] of Object.entries(results)) {
  lines.push(name);
  for (const [way, { median, least, most }] of Object.entries(ways)) lines.push(`  ${way.padEnd(26)} ${median.toFixed(0).padStart(8)}   (${least.toFixed(0)} to ${most.toFixed(0)})`);
}
console.log(lines.join('\n'));
const json = option('--json');
if (json) writeFileSync(json, `${JSON.stringify({ label, node: process.version, results }, null, 1)}\n`);
