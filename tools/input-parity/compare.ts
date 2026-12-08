// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// Seam 1 (W0A-4 INPUT1 part 4c-2, INPUT1 spec §15): every parity-corpus row read twice into one expression store,
// by today's reading (Compute Engine: parseRow, then readRelations or readFormula) and by the new one (the input
// language's WebAssembly module, the strict contract decoder, the Equation page's bridge (W0B-1), then the same readers), compared by
// relation keys. Each row lands in one class:
// - same: equal keys;
// - unread: neither side reads it as an Equation row (a rule whose fix makes both read it alike is recorded);
// - explained: one rule's switches or fixes (their UTF-16 edits) applied to the row, both sides read it again and
//   agree; the rule is named;
// - new-only / today-only: one side reads it, named by the new reader's errors on the row, else by the rule behind
//   the new reading (the NAMED table);
// - unexplained: none of these. The tool then exits 1.
// With --write the report goes to docs/architecture/input/seam1-report.md and tools/input-parity/report.json;
// without it, both must equal this run's, so any change to a reading is reviewed.
//
// Usage: npm run report:input-seam1 (builds the plain module, then checks the pinned report) or
// npm run update:input-seam1 (writes it); or npx vite-node tools/input-parity/compare.ts [--write] [<module.wasm>].
import { readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { parseRow } from '../../src/lib/new-equation/testing/latex-rows';
import { DEFAULT_EQUATION_LIMITS } from '../../src/lib/new-equation/types';
import { ExecutionContext } from '../../src/lib/symbolic-engine/equation/core/execution';
import { ExpressionStore } from '../../src/lib/symbolic-engine/equation/core/representation/expression';
import { canonicalFormula, formulaKey } from '../../src/lib/symbolic-engine/equation/core/representation/formula';
import { readFormula, readRelations } from '../../src/lib/symbolic-engine/equation/core/representation/mathjson';
import { canonicalRelation, relationKey } from '../../src/lib/symbolic-engine/equation/core/representation/relation';
import { ContractViolation, decodeBoundProblem, ROWS, VERSION, type BoundProblem, type Edit, type Fix } from '../../src/lib/input-language/contract';
import { lowerProblem } from '../../src/lib/new-equation/bridge';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const args = process.argv.slice(2);
const write = args.includes('--write');
const wasmPath = args.find(a => a.endsWith('.wasm')) ?? path.join(root, 'src/lib/input-language/generated/rezanova-input.wasm');
const REPORT_MD = path.join(root, 'docs/architecture/input/seam1-report.md');
const REPORT_JSON = path.join(root, 'tools/input-parity/report.json');

// ---- the module ----

const { instance } = await WebAssembly.instantiate(readFileSync(wasmPath), {});
const ex = instance.exports as Record<string, CallableFunction> & { memory: WebAssembly.Memory };
const encoder = new TextEncoder(), decoder = new TextDecoder('utf-8', { fatal: true });

function bindText(latex: string): string {
  const bytes = encoder.encode(JSON.stringify({ contract: ROWS, version: VERSION, rows: [{ math: latex }] }));
  const ptr = ex.ri_alloc(bytes.length) as number;
  new Uint8Array(ex.memory.buffer, ptr, bytes.length).set(bytes);
  const status = ex.ri_bind(ptr, bytes.length) as number;
  ex.ri_free(ptr, bytes.length);
  const out = decoder.decode(new Uint8Array(ex.memory.buffer, ex.ri_out_ptr() as number, ex.ri_out_len() as number));
  if (status !== 0) throw new Error(`the module refused ${JSON.stringify(latex)}: status ${status}, ${out}`);
  return out;
}
const bind = (latex: string): BoundProblem => decodeBoundProblem(bindText(latex));

/** The decoder refuses what contract version 2 does not allow (each corruption of a real document must throw). */
function selfCheck(): string[] {
  const text = bindText(String.raw`\sin x+\log_{2}y=1`);
  type Doc = Record<string, unknown> & { rows: { tree: Record<string, unknown> }[]; symbols: Record<string, unknown>[]; free: number[] };
  const corruptions: [string, (d: Doc) => unknown][] = [
    ['an unknown top-level key', d => ({ ...d, extra: 1 })],
    ['version 1', d => ({ ...d, version: 1 })],
    ['a node with an extra key', d => { d.rows[0].tree.extra = 1; return d; }],
    ['an unknown node kind', d => { d.rows[0].tree.k = 'mystery'; return d; }],
    ['a symbol with its keys reordered', d => { const { id, ...rest } = d.symbols[0]; d.symbols[0] = { ...rest, id }; return d; }],
    ['a free name with no symbol', d => { d.free.push(d.symbols.length); return d; }],
    ['a range ending before it starts', d => { d.rows[0].tree.at = [5, 1]; return d; }],
  ];
  const missed: string[] = [];
  for (const [what, corrupt] of corruptions) {
    try {
      decodeBoundProblem(JSON.stringify(corrupt(JSON.parse(text) as Doc)));
      missed.push(what);
    } catch (e) {
      // Refused, as it must be, by the decoder's own check (not by an error on the way).
      if (!(e instanceof ContractViolation)) missed.push(`${what} (failed with ${String(e)})`);
    }
  }
  return missed;
}

// ---- the two readings ----

/** A row's Equation reading: its keys, or why it is not read. */
type Reading = { readonly kind: 'ok'; readonly key: string } | { readonly kind: 'not'; readonly why: string; readonly rules: readonly string[] };
const not = (why: string, rules: readonly string[] = []): Reading => ({ kind: 'not', why, rules });

function keys(store: ExpressionStore, json: unknown, logic: boolean): Reading {
  if (logic) {
    const f = readFormula(store, json);
    if (f.kind === 'unsupported') return not(`unsupported ${f.head}`);
    if (f.kind === 'invalid') return not(`invalid: ${f.reason}`);
    return { kind: 'ok', key: formulaKey(store, canonicalFormula(store, f.value)) };
  }
  const r = readRelations(store, json);
  if (r.kind === 'unsupported') return not(`unsupported ${r.head}`);
  if (r.kind === 'invalid') return not(`invalid: ${r.reason}`);
  return { kind: 'ok', key: r.value.map(x => relationKey(store, canonicalRelation(store, x))).join(' & ') };
}

function today(store: ExpressionStore, latex: string): Reading {
  const row = parseRow(latex);
  if (row.kind === 'empty') return not('empty');
  if (row.kind === 'error') return not(row.message);
  return keys(store, row.json, row.logic === true);
}

function fresh(store: ExpressionStore, p: BoundProblem): Reading {
  const row = p.rows[0];
  if (row.kind !== 'math') return not(row.kind, p.diagnostics.filter(d => d.level === 'error').map(d => d.rule));
  const errors = p.diagnostics.filter(d => d.level === 'error').map(d => d.rule);
  if (errors.length > 0) return not('blocked', [...new Set(errors)]);
  const lowered = lowerProblem(p);
  if (lowered.refusals.length > 0) return not(`unsupported ${lowered.refusals[0].message}`);
  const relation = lowered.rows.find(r => !r.declared);
  if (!relation) return not('empty');
  return keys(store, relation.json, relation.logic === true);
}

// ---- explanations ----

/** The row with these edits applied (UTF-16 ranges of the main field; none overlapping), or undefined. */
function applyEdits(latex: string, edits: readonly Edit[]): string | undefined {
  const sorted = [...edits].sort((a, b) => b.at.start - a.at.start);
  let out = latex, limit = latex.length;
  for (const e of sorted) {
    if (e.at.row !== 0 || e.at.field !== 'main' || e.at.end > limit) return undefined;
    out = out.slice(0, e.at.start) + e.text + out.slice(e.at.end);
    limit = e.at.start;
  }
  return out;
}

type Candidate = { readonly rule: string; readonly title: string; readonly edits: readonly Edit[] };

/**
 * A rule's switches and fixes, grouped by rule and title: the same switch on every occurrence (each plain log to
 * log₁₀) is one candidate. Fixes that add or remove rows change the problem, not the row, and are not tried.
 */
function candidates(p: BoundProblem): Candidate[] {
  const groups = new Map<string, Candidate>();
  const add = (rule: string, fixes: readonly Fix[]) => {
    for (const f of fixes) {
      if (f.addRows.length > 0 || f.removeRows.length > 0 || f.edits.length === 0) continue;
      const k = `${rule}\u0000${f.title.replace(/ \(this occurrence\)$/, '')}`;
      const g = groups.get(k);
      groups.set(k, { rule, title: f.title, edits: [...(g?.edits ?? []), ...f.edits] });
    }
  };
  for (const r of p.readings) add(r.rule, r.switches);
  for (const d of p.diagnostics) add(d.rule, d.fixes);
  return [...groups.values()];
}

/**
 * The first rule whose switches or fixes explain the difference: applied to the row, both sides read the edited row
 * alike. Today's reading is read again too, so a rule naming what today misreads (formatting it reads as an
 * operand) explains as well as a switch to today's meaning (a plain log to log₁₀).
 */
function explain(latex: string, p: BoundProblem): Candidate | undefined {
  for (const c of candidates(p)) {
    const edited = applyEdits(latex, c.edits);
    if (edited === undefined) continue;
    const store = new ExpressionStore(new ExecutionContext({ ...DEFAULT_EQUATION_LIMITS }));
    const a = today(store, edited), b = fresh(store, bind(edited));
    if (a.kind === 'ok' && b.kind === 'ok' && a.key === b.key) return c;
  }
  return undefined;
}

/**
 * Spacing, which the new reader skips (INPUT1 spec §4) and no longer reports (user decision 2026-12-06, W0B-1 1c):
 * a row whose two readings agree once its spacing commands are blanked is explained by that, because today's reader
 * takes spacing as an operand (`5x\quad+\quad 6` read as 5·x·6).
 */
const SPACING = /\\(?:[,;:>! ]|quad|qquad|enspace|thinspace|medspace|thickspace|negthinspace|negmedspace|negthickspace)(?![A-Za-z])|~/g;
const SPACING_EXPLANATION: Candidate = { rule: 'spacing', title: 'reading skips spacing (INPUT1 spec §4)', edits: [] };
function explainSpacing(latex: string): Candidate | undefined {
  const blanked = latex.replace(SPACING, ' ');
  if (blanked === latex) return undefined;
  const store = new ExpressionStore(new ExecutionContext({ ...DEFAULT_EQUATION_LIMITS }));
  const a = today(store, blanked), b = fresh(store, bind(blanked));
  return a.kind === 'ok' && b.kind === 'ok' && a.key === b.key ? SPACING_EXPLANATION : undefined;
}

/**
 * Rows only one side reads with no reading or error rule on them, each named by the input-language rule behind the
 * new reading (spec section). The key is the side that does not read: today's reason (`today: …`) or the conversion's
 * (`new: …`); `row` narrows a broad reason to the rows it covers. Anything not here is unexplained.
 */
const NAMED: readonly { readonly key: string; readonly row?: RegExp; readonly name: string }[] = [
  { key: 'today: unsupported Degrees', name: 'language spec §15: x° is x·π/180 (the core has no Degrees)' },
  { key: 'today: unsupported Subscript', name: 'language spec §6: a constant subscript is part of the name (the core has no Subscript)' },
  { key: 'today: This row is incomplete.', row: /@[A-Za-z]/, name: 'language spec §6: @name is an explicit name (Compute Engine cannot read @)' },
  { key: 'today: Write one relation per row.', row: /@[A-Za-z]/, name: 'language spec §6: @name is an explicit name (Compute Engine cannot read @)' },
  { key: 'today: This row is incomplete.', row: /\\frac\{d\}/, name: 'INPUT1 spec §11: a lone d is a name (Compute Engine starts a derivative)' },
  { key: 'new: unsupported Re (the real part) is not solved yet.', name: 'language spec §8: Re is the real part (Compute Engine reads a name Re)' },
  { key: 'new: unsupported Im (the imaginary part) is not solved yet.', name: 'language spec §8: Im is the imaginary part (Compute Engine reads a name Im)' },
  { key: 'new: unsupported conj (the conjugate) is not solved yet.', name: 'language spec §8: conj is the conjugate (Compute Engine reads a name conj)' },
];
function named(latex: string, a: Reading, b: Reading): string | undefined {
  const key = a.kind === 'ok' ? `new: ${(b as { why: string }).why}` : `today: ${a.why}`;
  return NAMED.find(n => n.key === key && (n.row === undefined || n.row.test(latex)))?.name;
}

// ---- the corpus ----

type Class = 'same' | 'unread' | 'explained' | 'new-only' | 'today-only' | 'unexplained';
interface Result { readonly id: string; readonly latex: string; readonly class: Class; readonly rules: readonly string[]; readonly fix?: string; readonly today: string; readonly fresh: string }

const corpus = JSON.parse(readFileSync(path.join(root, 'tools/equation-parity/corpus.json'), 'utf8')) as { cases: { id: string; latex: string }[] };
const show = (r: Reading) => (r.kind === 'ok' ? 'read' : r.why);
const missed = selfCheck();
const results: Result[] = [];
const started = performance.now();
for (const c of corpus.cases) {
  const store = new ExpressionStore(new ExecutionContext({ ...DEFAULT_EQUATION_LIMITS }));
  const p = bind(c.latex);
  const a = today(store, c.latex), b = fresh(store, p);
  const base = { id: c.id, latex: c.latex, today: show(a), fresh: show(b) };
  const readingRules = [...new Set(p.readings.map(r => r.rule))];
  if (a.kind === 'ok' && b.kind === 'ok' && a.key === b.key) { results.push({ ...base, class: 'same', rules: readingRules }); continue; }
  if (a.kind !== 'ok' && b.kind !== 'ok') {
    // Neither reads it; a rule's fix that makes both read it alike is recorded (∪ between relations, fixed to ∨).
    const fixed = explain(c.latex, p);
    results.push({ ...base, class: 'unread', rules: b.rules, ...(fixed ? { fix: `${fixed.rule}: ${fixed.title}` } : {}) });
    continue;
  }
  const closed = explain(c.latex, p) ?? explainSpacing(c.latex);
  if (closed) { results.push({ ...base, class: 'explained', rules: [closed.rule], fix: closed.title }); continue; }
  const side: Class = a.kind === 'ok' ? 'today-only' : 'new-only';
  // A row only today reads is named by the new reader's errors on it; one only the new reader reads, by the rule
  // behind what today cannot read (a reading's chip on the row is not why today fails).
  const rules = a.kind === 'ok' && b.kind !== 'ok' ? b.rules : [];
  if (b.kind !== 'ok' || a.kind !== 'ok') {
    if (rules.length > 0) { results.push({ ...base, class: side, rules }); continue; }
    const name = named(c.latex, a, b);
    if (name) { results.push({ ...base, class: side, rules: [name] }); continue; }
  }
  results.push({ ...base, class: 'unexplained', rules: readingRules });
}
const elapsed = performance.now() - started;

// ---- the report ----

const CLASSES: Class[] = ['same', 'unread', 'explained', 'new-only', 'today-only', 'unexplained'];
const MEANING: Readonly<Record<Class, string>> = {
  same: 'equal relation keys',
  unread: 'neither side reads it as an Equation row',
  explained: "a rule's switch or fix, applied to the row, makes both readings agree",
  'new-only': 'only the new reader reads it; named by the rule behind its reading',
  'today-only': "only today's reader reads it; named by the new reader's error, or by the rule behind what it reads",
  unexplained: 'none of these: the tool fails',
};
const byClass = Object.fromEntries(CLASSES.map(k => [k, results.filter(r => r.class === k)])) as Record<Class, Result[]>;
const counts = Object.fromEntries(CLASSES.map(k => [k, byClass[k].length])) as Record<Class, number>;
console.log(`seam 1: ${results.length} rows in ${(elapsed / 1000).toFixed(1)} s: ${CLASSES.map(k => `${counts[k]} ${k}`).join(', ')}`);
for (const r of byClass.unexplained.slice(0, 40)) console.log(`  unexplained ${r.id} ${JSON.stringify(r.latex)}: today ${r.today}; new ${r.fresh} [${r.rules.join(', ')}]`);

const cell = (s: string) => s.replace(/\|/g, '\\|');
const code = (s: string) => `\`${cell(s)}\``;
const tally = (items: string[]) => [...items.reduce((m, k) => m.set(k, (m.get(k) ?? 0) + 1), new Map<string, number>())].sort((a, b) => b[1] - a[1] || (a[0] < b[0] ? -1 : 1));

const unreadKey = (r: Result) => `${r.today}\u0000${r.fresh}${r.rules.length ? ` (${r.rules.join(', ')})` : ''}\u0000${r.fix ?? ''}`;

function markdown(): string {
  const out = [
    '# Seam 1: the new reading against today\'s',
    '',
    'Generated by `npm run update:input-seam1` (W0A-4 INPUT1 part 4c-2, INPUT1 spec §15); do not edit by hand.',
    '',
    `Every row of the parity corpus (\`tools/equation-parity/corpus.json\`, ${results.length} rows) is read twice into one expression store:`,
    "- **today's reading:** Compute Engine (`parseRow`), then `readRelations` or `readFormula`;",
    '- **the new reading:** the input language\'s WebAssembly module, the strict decoder of contract version 2, the Equation page\'s bridge to solver rows (W0B-1 WIRING1; a plain log is the natural log, x° is x·π/180), then the same readers.',
    '',
    'Both are compared by relation keys. Each row lands in one class:',
    '',
    '| Class | Rows | Meaning |',
    '| --- | ---: | --- |',
    ...CLASSES.map(k => `| ${k} | ${counts[k]} | ${MEANING[k]} |`),
    '',
    '## Explained by a rule',
    '',
    '| Row | LaTeX | Rule | Switch or fix |',
    '| --- | --- | --- | --- |',
    ...byClass.explained.map(r => `| ${r.id} | ${code(r.latex)} | \`${r.rules[0]}\` | ${cell(r.fix ?? '')} |`),
    '',
    '## Read by the new reader only',
    '',
    '| Row | LaTeX | Named by | Today |',
    '| --- | --- | --- | --- |',
    ...byClass['new-only'].map(r => `| ${r.id} | ${code(r.latex)} | ${cell(r.rules.join(', '))} | ${cell(r.today)} |`),
    '',
    "## Read by today's reader only",
    '',
    '| Row | LaTeX | Named by | New reader |',
    '| --- | --- | --- | --- |',
    ...byClass['today-only'].map(r => `| ${r.id} | ${code(r.latex)} | ${cell(r.rules.map(x => (/^[a-z-]+$/.test(x) ? `\`${x}\`` : x)).join(', '))} | ${cell(r.fresh)} |`),
    '',
    '## Unread on both sides',
    '',
    'The last column names a rule whose fix, applied to the row, makes both sides read it alike.',
    '',
    '| Today | New reader | Rows | Fixed alike by |',
    '| --- | --- | --- | --- |',
    ...tally(byClass.unread.map(unreadKey)).map(([k]) => {
      const [t, n, f] = k.split('\u0000');
      const ids = byClass.unread.filter(r => unreadKey(r) === k).map(r => r.id);
      return `| ${cell(t)} | ${cell(n)} | ${ids.length}: ${ids.join(', ')} | ${cell(f)} |`;
    }),
    '',
    '## The same reading: the chips shown on those rows',
    '',
    '| Reading rule | Rows |',
    '| --- | ---: |',
    ...tally(byClass.same.flatMap(r => r.rules)).map(([k, v]) => `| \`${k}\` | ${v} |`),
    '',
  ];
  return out.join('\n');
}
const json = `${JSON.stringify({ counts, rows: results.filter(r => r.class !== 'same') }, null, 1)}\n`;
const md = markdown();
if (write) {
  writeFileSync(REPORT_JSON, json);
  writeFileSync(REPORT_MD, md);
  console.log(`wrote ${path.relative(root, REPORT_MD)} and ${path.relative(root, REPORT_JSON)}`);
} else {
  const pinned = (file: string) => { try { return readFileSync(file, 'utf8'); } catch { return ''; } };
  for (const [file, text] of [[REPORT_MD, md], [REPORT_JSON, json]]) {
    if (pinned(file) !== text) {
      console.error(`${path.relative(root, file)} differs from this run: review the change, then run with --write`);
      process.exitCode = 1;
    }
  }
}
for (const what of missed) console.error(`the contract decoder accepted ${what}`);
if (missed.length > 0 || counts.unexplained > 0) process.exitCode = 1;
