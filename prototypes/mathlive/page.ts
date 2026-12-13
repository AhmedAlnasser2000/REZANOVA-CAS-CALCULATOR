// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// The overlay prototype (W0A-5 MATHLIVE1 part 5b): the Equation page's rows on real MathLive, read by the input
// language's binder (WebAssembly) after every pause in typing, with our extension package drawing the marks, the
// gutter icons, the lightbulb and meaning menus and completion, and the side panel holding the Names chips and the
// Problems list (user decision, 2026-12-03). Nothing is solved.
import 'mathlive';
import 'mathlive/fonts.css';
import { convertLatexToMarkup, type MathfieldElement } from 'mathlive';
import '../../src/styles/themes/instrument.css';
import '../../src/lib/mathlive-ext/overlay/overlay.css';
import '../../src/lib/mathlive-ext/theme.css';
import './page.css';
import {
  complete, declaredNameShortcut, insertCompletion, keepCaretOutsideTokens, MarkLayer, meaningToken, openMenu, rangeAtPoint,
  readGeometry, rectOfRange, searchMeanings, wordBeforeCaret, type Completion, type Mark, type MenuLine, type Rect,
} from '../../src/lib/mathlive-ext';
import { configureMathLiveRuntime } from '../../src/mathlive-runtime';
import type { At, BoundProblem, Fix, Reading } from '../../src/lib/input-language/contract';
import { splitBinderText } from '../../src/lib/input-language/text';
import { loadBinder, type Binder } from './binder';
import { meaningSlot, type MeaningSlot } from './meaning-slot';
import { applyFix, covers, KEYWORDS, reach, rowInputs, type Row, type RowKind } from './model';

const raw = String.raw;
const EXAMPLES: readonly { label: string; rows: readonly Row[] }[] = [
  { label: 'Mixed sample', rows: [
    { kind: 'param', main: 'mass' },
    { kind: 'math', main: raw`mas\cdot a=F` },
    { kind: 'math', main: raw`I=I_0\left(e^{\htmlData{sym=elementary-charge}{e}V/(kT)}-1\right)` },
    { kind: 'math', main: raw`\log x=2` },
    { kind: 'math', main: raw`\sin x y=1` },
  ] },
  { label: "Coulomb's law", rows: [{ kind: 'math', main: raw`F\cdot r^{2}=k\cdot q_{1}q_{2}` }] },
  { label: 'Diode: two meanings of e', rows: [{ kind: 'param', main: raw`I_0,k,T>0` }, { kind: 'math', main: raw`I=I_0\left(e^{\htmlData{sym=elementary-charge}{e}V/(kT)}-1\right)` }] },
  { label: 'A plain log', rows: [{ kind: 'math', main: raw`\log x=2` }] },
  { label: 'Degrees', rows: [{ kind: 'math', main: raw`\sin30^{\circ}+\cos\left(\frac{\pi}{3}\right)=1` }, { kind: 'math', main: raw`\left(x^{2}\right)^{\circ}+x^{2^{\circ}}=1` }] },
  { label: 'A typo of a declared name', rows: [{ kind: 'param', main: 'mass' }, { kind: 'math', main: raw`mas\cdot a=F` }] },
  { label: 'A relation both ways', rows: [{ kind: 'math', main: raw`x<-2\cup x>2` }] },
  { label: 'Two readings', rows: [{ kind: 'math', main: raw`\sin x y=1` }] },
  { label: 'Electrical: j is the imaginary unit', rows: [
    { kind: 'constant', main: 'j', meaning: 'imaginary-i' }, { kind: 'math', main: raw`Z=R+j\omega L` }, { kind: 'math', main: 'V=iZ' },
  ] },
  { label: 'Diode with q and k', rows: [
    { kind: 'constant', main: 'q', meaning: 'elementary-charge' }, { kind: 'constant', main: 'k', meaning: 'boltzmann' },
    { kind: 'math', main: raw`I=I_s\left(e^{qV/(kT)}-1\right)` },
  ] },
  { label: 'Diode with constant e (the trap)', rows: [
    { kind: 'constant', main: 'e', meaning: 'elementary-charge' }, { kind: 'constant', main: 'k', meaning: 'boltzmann' },
    { kind: 'math', main: raw`I=I_s\left(e^{eV/(kT)}-1\right)` },
  ] },
  { label: 'Coulomb with constant e', rows: [{ kind: 'constant', main: 'e', meaning: 'elementary-charge' }, { kind: 'math', main: raw`F=k\cdot e^2/r^2` }] },
  { label: 'An unusual pair', rows: [{ kind: 'constant', main: 'x', meaning: 'pi' }, { kind: 'math', main: 'A=x r^2' }] },
];
/** Built-in functions offered by completion (the registry's words; `\operatorname` where LaTeX has no command). */
const FUNCTIONS = ['sin', 'cos', 'tan', 'cot', 'sec', 'csc', 'arcsin', 'arccos', 'arctan', 'sinh', 'cosh', 'tanh', 'exp', 'ln', 'log', 'det', 'max', 'min', 'gcd', 'lg', 'lb', 'sgn', 'erf', 'lcm'];
const COMMANDS = new Set(['sin', 'cos', 'tan', 'cot', 'sec', 'csc', 'arcsin', 'arccos', 'arctan', 'sinh', 'cosh', 'tanh', 'exp', 'ln', 'log', 'det', 'max', 'min', 'gcd']);
const ICONS = {
  error: '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M8 2h8l6 6v8l-6 6H8l-6-6V8z" fill="#d63a3a"/><path d="M12 6.5v7" stroke="#fff" stroke-width="2.6" stroke-linecap="round"/><circle cx="12" cy="17.3" r="1.5" fill="#fff"/></svg>',
  bulb: '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 2.5a6.5 6.5 0 0 0-3.9 11.7c.8.6 1.2 1.4 1.2 2.3V17h5.4v-.5c0-.9.4-1.7 1.2-2.3A6.5 6.5 0 0 0 12 2.5z" fill="#f2b01e"/><path d="M9.6 19h4.8M10.4 21.3h3.2" stroke="#8a6110" stroke-width="1.6" stroke-linecap="round"/></svg>',
};

interface RowView {
  readonly field: MathfieldElement; readonly layer: MarkLayer; readonly icon: HTMLButtonElement; readonly stop: () => void;
  readonly slot?: MeaningSlot;
}
let rows: Row[] = EXAMPLES[0].rows.map(r => ({ ...r }));
let views: RowView[] = [];
let problem: BoundProblem | undefined;
let binder: Binder | undefined;
let focused: number | undefined;
const undo: Row[][] = [];
const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;
const list = $<HTMLOListElement>('rows'), status = $<HTMLParagraphElement>('status'), toast = $<HTMLDivElement>('toast');

function el<K extends keyof HTMLElementTagNameMap>(tag: K, className = '', text = ''): HTMLElementTagNameMap[K] {
  const e = document.createElement(tag);
  if (className) e.className = className;
  if (text) e.textContent = unmark(text);
  return e;
}
/** A binder text as plain text: its maths markers (`\\(…\\)`, W0B-1 1b) dropped; the prototype shows LaTeX as written. */
const unmark = (text: string) => splitBinderText(text).map(p => p.text).join('');
const glyphOf = (at: At) => (rows[at.row]?.[at.field] ?? '').slice(at.start, at.end);

// ---- rows ----

function renderRows(focusRow?: number) {
  for (const v of views) { v.layer.destroy(); v.stop(); }
  list.replaceChildren();
  views = rows.map((row, i) => makeRow(row, i));
  bindNow();
  if (focusRow !== undefined) requestAnimationFrame(() => views[focusRow]?.field.focus());
}

function makeRow(row: Row, i: number): RowView {
  const li = el('li', 'row');
  li.dataset.row = String(i);
  li.dataset.kind = row.kind === 'math' ? 'math' : 'decl';
  li.dataset.keyword = row.kind;
  const gutter = el('span', 'gutter');
  const icon = el('button', 'gutter-icon');
  icon.type = 'button';
  icon.setAttribute('aria-label', `Row ${i + 1}: nothing to show`);
  gutter.append(el('span', 'num', String(i + 1)), icon);
  const kind = el('select', 'kind');
  kind.setAttribute('aria-label', `Row ${i + 1} kind`);
  for (const k of ['math', ...KEYWORDS]) kind.append(new Option(k === 'math' ? 'math row' : k, k, false, k === row.kind));
  kind.addEventListener('change', () => { undo.push(rows); rows = rows.map((r, k) => (k === i ? { ...r, kind: kind.value as RowKind } : r)); renderRows(i); });
  const fields = el('div', 'fields');
  const host = el('div', 'field-host');
  const field = document.createElement('math-field') as MathfieldElement;
  field.classList.add('mle-field');
  field.dataset.testid = `row-${i + 1}`;
  host.append(field);
  fields.append(host);
  // A constant row's meaning slot (W0A-8): typed with suggestions or picked from the list; it stores the id.
  const slot = row.kind === 'constant' ? meaningSlot({
    row: i, value: row.meaning ?? '', symbol: () => rows[i]?.main ?? '', meanings: () => binder?.meanings ?? [],
    commit: v => { rows[i] = { ...rows[i], meaning: v }; bindNow(); }, openMenu: () => openRowMenu(i),
  }) : undefined;
  if (slot) fields.append(slot.element);
  const remove = el('button', 'remove', '×');
  remove.type = 'button';
  remove.setAttribute('aria-label', `Remove row ${i + 1}`);
  remove.addEventListener('click', () => { undo.push(rows); rows = rows.length > 1 ? rows.filter((_, k) => k !== i) : [{ kind: 'math', main: '' }]; renderRows(); });
  li.append(gutter, kind, fields, remove);
  list.append(li);
  field.smartFence = true;
  field.setValue(row.main);
  const layer = new MarkLayer(field, host);
  const stopGuard = keepCaretOutsideTokens(field);
  field.addEventListener('input', () => { rows[i] = { ...rows[i], main: field.getValue() }; scheduleBind(); updateCompletion(i); });
  field.addEventListener('focus', () => { focused = i; updateGutters(); });
  field.addEventListener('blur', () => setTimeout(() => {
    if (focused === i && !field.hasFocus()) { focused = undefined; updateGutters(); }
    if (completion?.row === i) closeCompletion();
  }, 150));
  field.addEventListener('keydown', e => onFieldKey(i, e), { capture: true });
  field.addEventListener('pointerup', e => onFieldClick(i, e));
  icon.addEventListener('click', () => openRowMenu(i));
  return { field, layer, icon, stop: stopGuard, slot };
}

// ---- binding, marks, gutter, panel ----

let bindTimer = 0;
function scheduleBind() { clearTimeout(bindTimer); bindTimer = window.setTimeout(bindNow, 120); }
function bindNow() {
  if (!binder) return;
  try {
    problem = binder.bind(rowInputs(rows));
    status.textContent = `Read by the input language: ${rows.length} row${rows.length > 1 ? 's' : ''}, ${problem.symbols.length} symbols.`;
  } catch (e) {
    status.textContent = String(e);
    return;
  }
  views.forEach((v, i) => {
    v.layer.set(marksOf(i));
    v.slot?.mark(problem?.diagnostics.find(d => d.at.row === i && d.at.field === 'meaning')?.message);
  });
  updateGutters();
  renderPanel();
  const declared = problem.symbols.filter(s => s.origin.k === 'declared').map(s => s.key.replace(/ /g, ''));
  for (const v of views) v.field.onInlineShortcut = declaredNameShortcut(declared);
}

/** The marks of a row: its diagnostics by level, and its meaning tokens when one letter has two meanings. */
function marksOf(i: number): Mark[] {
  const p = problem;
  if (!p) return [];
  const marks: Mark[] = p.diagnostics.filter(d => d.at.row === i && d.at.field === 'main' && d.at.end > d.at.start)
    .map(d => ({ start: d.at.start, end: d.at.end, kind: d.level, label: unmark(d.message) }));
  if (p.diagnostics.some(d => d.rule === 'two-meanings')) {
    const text = rows[i].main;
    for (const m of text.matchAll(/\\htmlData\{sym=[a-z0-9-]+\}\{/g)) {
      const start = m.index + m[0].length, end = text.indexOf('}', start);
      if (end > start) marks.push({ start, end, kind: 'meaning-2', label: 'A meaning chosen for this occurrence' });
    }
  }
  return marks;
}

function rowState(i: number): 'error' | 'bulb' | undefined {
  const p = problem;
  if (!p) return undefined;
  if (p.diagnostics.some(d => d.at.row === i && d.level === 'error')) return 'error';
  const offers = p.readings.some(r => r.at.row === i && r.switches.length > 0) || p.diagnostics.some(d => d.at.row === i && d.fixes.length > 0);
  return focused === i && offers ? 'bulb' : undefined;
}

function updateGutters() {
  views.forEach((v, i) => {
    const state = rowState(i);
    if (state) v.icon.dataset.state = state; else delete v.icon.dataset.state;
    v.icon.innerHTML = state ? ICONS[state] : '';
    v.icon.setAttribute('aria-label', state === 'error' ? `Row ${i + 1}: a problem blocks solving; open the menu` : state === 'bulb' ? `Row ${i + 1}: readings and fixes; open the menu` : `Row ${i + 1}: nothing to show`);
  });
}

function chip(latex: string, className = 'chip') {
  const c = el('span', className);
  c.innerHTML = convertLatexToMarkup(latex);
  return c;
}

function renderPanel() {
  const p = problem;
  if (!p) return;
  const sym = (id: number) => p.symbols[id];
  // Unknowns: the declared targets, else Equation's automatic pick (x, y, z, t, then alphabetical; one per equation).
  const equations = p.rows.filter(r => r.kind === 'math' && r.tree.k === 'infix' && (r.tree.rest as { op: string }[]).some(o => o.op === 'eq')).length;
  const order = (k: string) => { const at = ['x', 'y', 'z', 't'].indexOf(k); return at < 0 ? 4 : at; };
  const auto = [...p.free].sort((a, b) => order(sym(a).key) - order(sym(b).key) || (sym(a).key < sym(b).key ? -1 : 1)).slice(0, equations);
  const targets = p.targets.length > 0 ? p.targets : auto;
  const params = [...new Set([...p.free, ...p.symbols.filter(s => s.kind.k === 'param').map(s => s.id)])].filter(id => !targets.includes(id));
  const fill = (id: string, ids: readonly number[]) => {
    const box = $(id);
    box.replaceChildren(...(ids.length ? ids.map(k => chip(sym(k).display)) : [el('span', 'empty', 'none')]));
  };
  fill('solve-for', targets);
  fill('params', params);
  // Declared constants (W0A-8): the name and what it means, solid like every declaration.
  const nameOf = (id: string) => binder?.meanings.find(m => m.id === id)?.name ?? id;
  const constants = p.symbols.filter(s => s.kind.k === 'constant' && s.origin.k === 'declared');
  $('constants').replaceChildren(...(constants.length ? constants.map(s => {
    const c = chip(s.display, 'chip chip--constant');
    c.append(document.createTextNode(` · ${nameOf((s.kind as { id: string }).id)}`));
    return c;
  }) : [el('span', 'empty', 'none')]));
  const groups = new Map<string, Reading[]>();
  for (const r of p.readings.filter(r => r.rule !== 'declared-meaning')) groups.set(r.text, [...(groups.get(r.text) ?? []), r]);
  $('readings').replaceChildren(...(groups.size ? [...groups].map(([text, rs]) => {
    const b = el('button', 'chip chip--reading', rs.length > 1 ? `${text} ×${rs.length}` : text);
    b.type = 'button';
    b.addEventListener('click', () => openRowMenu(rs[0].at.row, { start: rs[0].at.start, end: rs[0].at.end }));
    return b;
  }) : [el('span', 'empty', 'none')]));
  const n = (level: string) => p.diagnostics.filter(d => d.level === level).length;
  $('counts').textContent = `✖ ${n('error')}  ▲ ${n('warning')}  • ${n('hint')}`;
  const mark = { error: '✖', warning: '▲', hint: '•' };
  $('problems').replaceChildren(...(p.diagnostics.length ? p.diagnostics.map(d => {
    const li = el('li', 'problem');
    li.dataset.level = d.level;
    const text = el('span', 'problem-text', d.message);
    text.append(el('small', '', `Row ${d.at.row + 1} · ${d.rule}`));
    text.addEventListener('click', () => jump(d.at));
    const fixes = el('span', 'problem-fixes');
    for (const f of d.fixes) {
      const b = el('button', '', f.title);
      b.type = 'button';
      b.addEventListener('click', () => apply(f, f.title));
      fixes.append(b);
    }
    li.append(el('span', 'problem-mark', mark[d.level]), text);
    if (d.fixes.length) li.append(fixes);
    return li;
  }) : [el('li', 'empty', 'No problems.')]));
}

// ---- menus ----

function merged(title: string, readings: readonly Reading[], switchTitle: string): Fix {
  return { title, edits: readings.flatMap(r => r.switches.find(s => s.title === switchTitle)?.edits ?? []), addRows: [], removeRows: [], jump: null };
}

function linesFor(i: number, range?: { start: number; end: number }): MenuLine[] {
  const p = problem;
  if (!p) return [];
  const here = (at: At) => (range ? covers(at, i, range.start, range.end) : at.row === i);
  const lines: MenuLine[] = [];
  for (const d of p.diagnostics.filter(d => here(d.at))) {
    for (const f of d.fixes) lines.push({ kind: 'fix', label: f.title, detail: reach(f) || undefined, run: () => apply(f, f.title) });
    lines.push({ kind: 'explain', label: d.message, detail: `${d.rule} · ${d.level}` });
  }
  for (const r of p.readings.filter(r => here(r.at))) {
    lines.push({ kind: 'reading', label: r.text, detail: r.rule });
    for (const s of r.switches) {
      lines.push({ kind: 'switch', label: s.title, detail: reach(s) || undefined, run: () => apply(s, s.title) });
      if (r.rule !== 'default-meaning' || !s.title.endsWith('(this occurrence)')) continue;
      // The same meaning for every occurrence in this row present now (a one-time action, spec §15).
      const glyph = glyphOf(r.at), base = s.title.replace(' (this occurrence)', '');
      const inRow = p.readings.filter(q => q.rule === 'default-meaning' && q.at.row === i && glyphOf(q.at) === glyph && q.switches.some(t => t.title === s.title));
      if (inRow.length > 1) {
        const f = merged(`${base} (every ${glyph} in row ${i + 1})`, inRow, s.title);
        lines.push({ kind: 'switch', label: f.title, detail: reach(f), run: () => apply(f, f.title) });
      }
      // The whole problem is the binder's own switch: a `constant` row (W0A-8).
    }
    if (r.switches.some(s => s.title.endsWith('(this occurrence)'))) {
      lines.push({ kind: 'switch', label: 'More constants…', detail: 'any constant, for this occurrence', run: () => moreConstants(r) });
    }
  }
  return lines;
}

/** Every other constant for one occurrence (any symbol may take any constant), as a token. */
function moreConstants(r: Reading) {
  const glyph = glyphOf(r.at), offered = r.switches.map(s => s.title).join(' | ') + r.text;
  const lines: MenuLine[] = searchMeanings(binder?.meanings ?? [], glyph, '')
    .filter(m => !offered.includes(m.name))
    .map(m => {
      const fix: Fix = { title: `${m.name} (this occurrence)`, edits: [{ at: r.at, text: meaningToken(m.id, glyph) }], addRows: [], removeRows: [], jump: null };
      return { kind: 'switch', label: fix.title, detail: m.symbols.length ? `usually ${m.symbols.join(', ')}` : undefined, run: () => apply(fix, fix.title) };
    });
  const v = views[r.at.row];
  if (!v) return;
  const anchor = rectOfRange(readGeometry(v.field), r.at.start, r.at.end) ?? v.icon.getBoundingClientRect();
  openMenu({ anchor, title: `${glyph}: more constants`, lines: lines.map(l => ({ ...l, label: unmark(l.label) })), returnFocus: v.field });
}

function openRowMenu(i: number, range?: { start: number; end: number }, anchor?: Rect) {
  const v = views[i];
  if (!v) return;
  let lines = linesFor(i, range);
  if (lines.length === 0 && range) lines = linesFor(i);
  if (lines.length === 0) lines = [{ kind: 'reading', label: 'This row reads with no defaults and no problems.' }];
  const geometry = readGeometry(v.field);
  const at = anchor ?? (range ? rectOfRange(geometry, range.start, range.end) : undefined) ?? v.icon.getBoundingClientRect();
  const what = range ? `: ${glyphOf({ row: i, field: 'main', start: range.start, end: range.end })}` : '';
  openMenu({ anchor: at, title: `Row ${i + 1}${what}`, lines: lines.map(l => ({ ...l, label: unmark(l.label) })), returnFocus: v.field });
}

/** The symbol at the caret (the one before it, else after it), as a LaTeX range. */
function rangeAtCaret(i: number): { start: number; end: number } | undefined {
  const field = views[i].field, geometry = readGeometry(field), caret = field.position;
  const atom = geometry.placed?.find(a => a.leaf && a.offset === caret) ?? geometry.placed?.find(a => a.leaf && a.offset === caret + 1);
  return atom ? { start: atom.start, end: atom.end } : undefined;
}

function onFieldKey(i: number, e: KeyboardEvent) {
  if (completion?.row === i) {
    if (e.key === 'ArrowDown' || e.key === 'ArrowUp') { completion.index = (completion.index + (e.key === 'ArrowDown' ? 1 : -1) + completion.items.length) % completion.items.length; drawCompletion(); }
    else if (e.key === 'Tab') acceptCompletion();
    else if (e.key === 'Escape') closeCompletion();
    else return;
    e.preventDefault();
    e.stopPropagation();
    return;
  }
  if (((e.ctrlKey || e.metaKey) && e.key === '.') || (e.altKey && e.key === 'Enter')) {
    e.preventDefault();
    e.stopPropagation();
    openRowMenu(i, rangeAtCaret(i));
  }
}

function onFieldClick(i: number, e: PointerEvent) {
  const v = views[i], geometry = readGeometry(v.field);
  const range = rangeAtPoint(v.field, geometry, e.clientX, e.clientY);
  if (!range) return;
  const marked = marksOf(i).some(m => m.start <= range.start && range.end <= m.end);
  if (marked) openRowMenu(i, range, rectOfRange(geometry, range.start, range.end));
}

// ---- applying, undo, jumping ----

function apply(fix: Fix, title: string) {
  undo.push(rows.map(r => ({ ...r })));
  const before = rows.length;
  rows = applyFix(rows, fix);
  if (fix.addRows.length || fix.removeRows.length || rows.length !== before || fix.edits.some(e => e.at.field !== 'main')) renderRows();
  else {
    rows.forEach((r, k) => { if (views[k].field.getValue() !== r.main) views[k].field.setValue(r.main); });
    bindNow();
  }
  if (fix.jump) jump(fix.jump);
  showToast(`Applied: ${title}`);
}

function jump(at: At) {
  const v = views[at.row];
  if (!v) return;
  v.field.focus();
  const geometry = readGeometry(v.field);
  const atoms = geometry.placed?.filter(a => a.leaf && a.start >= at.start && a.end <= at.end) ?? [];
  if (atoms.length) v.field.selection = { ranges: [[Math.min(...atoms.map(a => a.offset)) - 1, Math.max(...atoms.map(a => a.offset))]], direction: 'forward' };
}

function showToast(text: string) {
  toast.replaceChildren(el('span', '', text));
  const b = el('button', '', 'Undo');
  b.type = 'button';
  b.addEventListener('click', () => { const last = undo.pop(); if (last) { rows = last; renderRows(); } toast.hidden = true; });
  toast.append(b);
  toast.hidden = false;
  clearTimeout(Number(toast.dataset.timer));
  toast.dataset.timer = String(setTimeout(() => { toast.hidden = true; }, 8000));
}

// ---- completion ----

let completion: { row: number; items: Completion[]; index: number; from: number; to: number; box: HTMLUListElement } | undefined;

function entries(): Completion[] {
  const declared = (problem?.symbols ?? []).filter(s => s.origin.k === 'declared').map(s => s.key.replace(/ /g, '')).filter(k => /^[A-Za-z]+$/.test(k));
  return [
    ...[...new Set(declared)].map(k => ({ label: k, latex: k.length > 1 ? `\\mathit{${k}}` : k, source: 'declared' })),
    ...FUNCTIONS.map(f => ({ label: f, latex: COMMANDS.has(f) ? `\\${f}` : `\\operatorname{${f}}`, source: 'function' })),
  ];
}

function updateCompletion(i: number) {
  const field = views[i].field, geometry = readGeometry(field), caret = field.position;
  const word = wordBeforeCaret(geometry, caret);
  const items = word ? complete(word.word, word.afterNumber, entries()).slice(0, 6) : [];
  if (!word || items.length === 0) { closeCompletion(); return; }
  const box = completion?.box ?? el('ul', 'mle-completion');
  box.setAttribute('role', 'listbox');
  box.setAttribute('aria-label', 'Suggestions');
  completion = { row: i, items, index: 0, from: word.from, to: word.to, box };
  const b = geometry.infos[caret]?.bounds ?? field.getBoundingClientRect();
  box.style.left = `${b.left}px`;
  box.style.top = `${b.bottom + 6}px`;
  if (!box.isConnected) document.body.append(box);
  drawCompletion();
}

function drawCompletion() {
  if (!completion) return;
  const c = completion;
  c.box.replaceChildren(...c.items.map((item, k) => {
    const li = el('li');
    li.setAttribute('role', 'option');
    li.setAttribute('aria-selected', String(k === c.index));
    li.append(el('span', '', item.label), el('small', '', item.source));
    li.addEventListener('pointerdown', e => { e.preventDefault(); c.index = k; acceptCompletion(); });
    return li;
  }));
}

function acceptCompletion() {
  const c = completion;
  if (!c) return;
  closeCompletion();
  insertCompletion(views[c.row].field, c.from, c.to, c.items[c.index]);
}

function closeCompletion() { completion?.box.remove(); completion = undefined; }

// ---- start ----

const examples = $<HTMLSelectElement>('examples');
EXAMPLES.forEach((x, k) => examples.append(new Option(x.label, String(k))));
examples.addEventListener('change', () => { undo.push(rows); rows = EXAMPLES[Number(examples.value)].rows.map(r => ({ ...r })); renderRows(); });
$('add-math').addEventListener('click', () => { rows = [...rows, { kind: 'math', main: '' }]; renderRows(rows.length - 1); });
$('add-decl').addEventListener('click', () => { rows = [{ kind: 'param', main: '' }, ...rows]; renderRows(0); });

configureMathLiveRuntime();
declare global { interface Window { prototype: { rows: () => readonly Row[]; problem: () => BoundProblem | undefined; ready: Promise<void> } } }
window.prototype = {
  rows: () => rows,
  problem: () => problem,
  ready: customElements.whenDefined('math-field').then(async () => {
    renderRows();
    try { binder = await loadBinder(); bindNow(); } catch (e) { status.textContent = `The input language could not load: ${String(e)}`; }
  }),
};
