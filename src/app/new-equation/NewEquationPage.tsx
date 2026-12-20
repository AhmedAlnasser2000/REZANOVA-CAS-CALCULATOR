// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { GuideLink } from '../shell/GuideLink';
import { useEffect, useLayoutEffect, useMemo, useRef, useState, type KeyboardEvent, type PointerEvent, type RefObject } from 'react';
import { useLightDismiss } from '../../components/useLightDismiss';
import type { MathfieldElement } from 'mathlive';
import type { RowInput } from '../../lib/input-language/contract';
import { checkRows, isEmptyDeclaration, pickOrder } from '../../lib/new-equation/rows';
import type { EquationDraft, EquationLimits } from '../../lib/new-equation/types';
import type { WorkspaceInstance } from '../runtime/workspace-instances';
import { answerOutdated, CHOOSE_UNKNOWN, emptyRowNotice, resolvedTargets, type NewEquationRuntime } from '../runtime/useNewEquationRuntime';
import { EquationRow } from './EquationRow';
import { NewEquationAnswer } from './NewEquationAnswer';
import { KEYWORDS, type Keyword } from './row-kinds';
import { NamesPanel } from './NamesPanel';
import { namesOf, problemsOf, type ProblemLine } from './panel-model';
import { ProblemsPanel } from './ProblemsPanel';
import { rowProblems } from './row-problems';
import { useBoundProblem } from './useBoundProblem';
import { problemReader } from '../../lib/new-equation/problem-reader';
import { newEquationKeyboardLayouts, symbolTooltip } from './symbols';
import '../../lib/mathlive-ext/theme.css'; // MathLive's public colour variables for fields with the class mle-field
import '../../styles/app/new-equation.css';
import { isTouchScreen } from '../../lib/device/phone';

const math = (...rows: string[]): RowInput[] => rows.map(m => ({ math: m }));
const EXAMPLES: readonly { label: string; rows: RowInput[] }[] = [
  { label: 'Quadratic', rows: math('x^2-5x+6=0') },
  { label: 'System', rows: math('x^2+y^2=5', 'xy=2') },
  { label: 'Inequality', rows: math('x^2-4\\le0') },
  { label: 'Trigonometric', rows: math('\\sin x=\\frac{1}{2}') },
  { label: 'With an assumption', rows: math('x^2=a', 'a>0') },
  { label: 'Region', rows: math('x^2+y^2<1', 'y>x') },
  { label: 'For all (∀)', rows: math('\\forall x: x^2+ax+1>0') },
  { label: 'Statement', rows: math('\\forall x:\\exists y: y>x^2') },
  // Declaration rows (W0B-1 WIRING1): the diode equation with its two constants, and parameters with guards.
  { label: 'Diode (constants)', rows: [
    { keyword: 'constant', main: 'q', meaning: 'elementary-charge' }, { keyword: 'constant', main: 'k', meaning: 'boltzmann' },
    { keyword: 'param', main: 'I_{s},T>0' }, { keyword: 'var', main: 'V' }, { math: 'I=I_{s}\\left(e^{\\frac{qV}{kT}}-1\\right)' },
  ] },
  { label: 'Parameters (param)', rows: [{ keyword: 'param', main: 'a,b>0', where: 'a<b' }, { math: 'x^2-(a+b)x+ab=0' }] },
];
const LIMIT_LABELS: Readonly<Record<keyof EquationLimits, string>> = { work: 'Work', allocation: 'Memory (allocation units)' };

// Fixed placement keeps a picker out of the page's scrollable area. On short
// screens, split a long list into columns before resorting to internal scrolling.
function positionPicker(panel: HTMLDivElement, anchor: HTMLElement) {
  const rect = anchor.getBoundingClientRect();
  const above = rect.top - 14, below = window.innerHeight - rect.bottom - 14;
  const width = document.documentElement.clientWidth - 16;
  const style = panel.style;
  style.gridTemplateColumns = '1fr';
  style.maxHeight = 'none';
  if (panel.offsetHeight > Math.max(above, below) && width >= 400) {
    style.gridTemplateColumns = 'repeat(2, minmax(190px, 1fr))';
  }
  const flip = panel.offsetHeight > below && above > below;
  style.maxHeight = Math.max(0, flip ? above : below) + 'px';
  style.left = Math.max(8, Math.min(rect.left, width + 8 - panel.offsetWidth)) + 'px';
  style.top = (flip ? rect.top - 6 - panel.offsetHeight : rect.bottom + 6) + 'px';
}

function usePickerPlacement(open: boolean, trigger: RefObject<HTMLElement | null>, menu: RefObject<HTMLDivElement | null>) {
  useLayoutEffect(() => {
    const panel = menu.current, anchor = trigger.current;
    if (!open || !panel || !anchor) return;
    const place = () => positionPicker(panel, anchor);
    place();
    window.addEventListener('resize', place);
    window.addEventListener('scroll', place, true);
    return () => {
      window.removeEventListener('resize', place);
      window.removeEventListener('scroll', place, true);
    };
  }, [open, trigger, menu]);
}

export default function NewEquationPage({ instance, runtime, hiddenRules = [], onHiddenRulesChange = () => {} }: {
  instance: WorkspaceInstance;
  runtime: NewEquationRuntime;
  /** The warning and hint rules hidden in Settings (W0B-1 WIRING1 part 1b). */
  hiddenRules?: readonly string[];
  onHiddenRulesChange?: (hiddenRules: string[]) => void;
}) {
  const draft = runtime.draftOf(instance.id), view = runtime.views[instance.id] ?? {};
  const fields = useRef<(MathfieldElement | null)[]>([]);
  // The where fields and meaning boxes by row, and the Problems heading, for the side panel (W0B-1 1b).
  const otherFields = useRef(new Map<string, HTMLElement>());
  const problemsHeading = useRef<HTMLHeadingElement>(null);
  // The Example and Declaration pickers close on an outside press, Escape (focus back to its summary) or Tab out (GRAPHING-UI1).
  const [declOpen, setDeclOpen] = useState(false);
  const declMenu = useRef<HTMLDivElement>(null);
  const declSummary = useRef<HTMLElement>(null);
  const declTriggers = useMemo(() => [declSummary], []);
  useLightDismiss({ open: declOpen, onClose: () => setDeclOpen(false), layerRef: declMenu, triggerRefs: declTriggers });
  const [examplesOpen, setExamplesOpen] = useState(false);
  const examplesMenu = useRef<HTMLDivElement>(null);
  const examplesSummary = useRef<HTMLElement>(null);
  const examplesTriggers = useMemo(() => [examplesSummary], []);
  useLightDismiss({ open: examplesOpen, onClose: () => setExamplesOpen(false), layerRef: examplesMenu, triggerRefs: examplesTriggers });
  usePickerPlacement(declOpen, declSummary, declMenu);
  usePickerPlacement(examplesOpen, examplesSummary, examplesMenu);
  const focusRow = useRef<number | undefined>(undefined);
  const keyboardLayouts = useMemo(() => newEquationKeyboardLayouts(), []);
  // The tooltip of the logic symbol under the pointer in a row (∧, ∨, ¬), placed beside it.
  const [hover, setHover] = useState<{ row: number; text: string; x: number; y: number } | undefined>(undefined);
  const hoverAt = (i: number) => (e: PointerEvent<HTMLDivElement>) => {
    const field = fields.current[i];
    if (!field || typeof field.getOffsetFromPoint !== 'function') return;
    // The caret offset nearest the pointer sits beside the symbol: the atom on either side whose box holds the pointer.
    const offset = field.getOffsetFromPoint(e.clientX, e.clientY, { bias: 0 });
    const info = [offset, offset + 1].map(o => field.getElementInfo(o)).find(x => x?.bounds && x.bounds.left <= e.clientX && e.clientX <= x.bounds.right);
    const text = symbolTooltip(info?.latex);
    if (!text) { if (hover) setHover(undefined); return; }
    const box = e.currentTarget.getBoundingClientRect();
    if (hover?.row === i && hover.text === text) return;
    setHover({ row: i, text, x: (info?.bounds?.left ?? e.clientX) - box.left, y: (info?.bounds?.bottom ?? e.clientY) - box.top + 4 });
  };
  // Rows are bound off the main thread by the input binder (W0B-1 WIRING1); never during render.
  const bound = useBoundProblem(instance.id, draft.rows);
  const lowered = bound.settled?.lowered;
  const targets = resolvedTargets(draft, lowered);
  const check = checkRows(lowered?.rows ?? [], targets, draft.domain);
  // Only undeclared free names and declared unknowns can be chosen (parameters and constants never are).
  const names = pickOrder([...(lowered?.candidates ?? []), ...(lowered?.targets ?? [])]);
  const response = view.response;
  const shownRun = view.preview ?? response;
  const outdated = answerOutdated(draft, shownRun, targets);
  const problems = rowProblems(draft.rows, bound.settled, bound.settledRows, check, shownRun && !outdated ? shownRun : undefined);
  // An empty declaration row shows no note (it would push the rows below down); the line beside Solve names it.
  const emptyRow = draft.rows.findIndex(isEmptyDeclaration);
  const blocked = !bound.settled || bound.settled.problem.blocked || (lowered?.refusals.length ?? 0) > 0;
  const ready = !blocked && check.ready;
  const update = (patch: Partial<EquationDraft>) => runtime.change(instance.id, { ...draft, ...patch });
  const solve = () => void runtime.run(instance.id);

  // A row added by Shift+Enter or "+ Add row" takes the focus once it is rendered.
  useEffect(() => {
    if (focusRow.current === undefined) return;
    fields.current[focusRow.current]?.focus();
    focusRow.current = undefined;
  });

  const setRow = (i: number, row: RowInput) => update({ rows: draft.rows.map((r, k) => (k === i ? row : r)) });
  const addRow = (after: number, row: RowInput = { math: '' }) => { update({ rows: [...draft.rows.slice(0, after + 1), row, ...draft.rows.slice(after + 1)] }); focusRow.current = after + 1; };
  const addDeclaration = (keyword: Keyword) => addRow(draft.rows.length - 1, keyword === 'constant' ? { keyword, main: '', meaning: '' } : { keyword, main: '' });
  // Deleting a row drops the chosen unknowns that no longer appear in any row (PAGE-FIX, user decision): never back to
  // Automatic. Checked on the first clean reading after the deletion, never while the binding fails.
  const pruneAfterRemoval = useRef(false);
  const removeRow = (i: number) => {
    pruneAfterRemoval.current = draft.targets !== null;
    update({ rows: draft.rows.length > 1 ? draft.rows.filter((_, k) => k !== i) : [{ math: '' }] });
  };
  useEffect(() => {
    if (!pruneAfterRemoval.current) return;
    if (draft.targets === null) { pruneAfterRemoval.current = false; return; }
    const reading = bound.current;
    if (reading?.kind !== 'ok' || reading.problem.blocked || reading.lowered.refusals.length > 0) return;
    pruneAfterRemoval.current = false;
    const present = new Set([...reading.lowered.candidates, ...reading.lowered.targets]);
    const kept = draft.targets.filter(t => present.has(t));
    if (kept.length !== draft.targets.length) update({ targets: kept });
  });
  const setTargets = (next: string[] | null) => update({ targets: next });
  // The side panel (W0B-1 1b) reads the last settled reading, like the rows' notes.
  const settled = bound.settled;
  const panelNames = settled ? namesOf(settled.problem, targets, names, problemReader.meanings ?? []) : undefined;
  // An empty declaration row is not a problem until Solve (PAGE-FIX): the line beside Solve names it.
  const lines = settled ? problemsOf(settled.problem, settled.lowered, check.rows, hiddenRules)
    .filter(l => { const row = bound.settledRows?.[l.row]; return !(row && isEmptyDeclaration(row)); }) : [];
  const goTo = (line: ProblemLine) => {
    const other = line.field === 'main' ? undefined : otherFields.current.get(`${line.row}:${line.field}`);
    (other ?? fields.current[line.row])?.focus();
  };
  // Ctrl+Shift+M (⌘+Shift+M) reaches the Problems panel, from anywhere on the page.
  const pageKeys = (e: KeyboardEvent<HTMLElement>) => {
    if ((e.ctrlKey || e.metaKey) && e.shiftKey && !e.altKey && e.key.toLowerCase() === 'm') {
      e.preventDefault();
      problemsHeading.current?.focus();
    }
  };

  return <main className="new-equation-page" data-testid="new-equation-page" onKeyDown={pageKeys}>
    <header>
      <div><h1>Equation</h1><p>Equations, inequalities and systems · exact answers with separate verification</p></div>
      <GuideLink article="algebra-new-equation" />
      <button onClick={runtime.open}>New tab</button>
    </header>

    <section className="ne-panel" aria-label="Rows">
      <ol className="ne-rows">
        {draft.rows.map((row, i) => {
          const problem = problems[i];
          return <EquationRow key={i} index={i} row={row} problem={problem} meanings={problemReader.meanings ?? []}
            keyboardLayouts={keyboardLayouts} mainRef={el => { fields.current[i] = el; }}
            fieldRef={(field, el) => { if (el) otherFields.current.set(`${i}:${field}`, el); else otherFields.current.delete(`${i}:${field}`); }} onChange={next => setRow(i, next)}
            onRemove={() => removeRow(i)} onAddBelow={() => addRow(i)} onSubmit={solve} onPointerMove={hoverAt(i)} onPointerLeave={() => setHover(undefined)}>
            {hover?.row === i && <span className="ne-symbol-tip" role="tooltip" data-testid="new-equation-symbol-tip" style={{ left: hover.x, top: hover.y }}>{hover.text}</span>}
            {problem.kind === 'assumption' && <p className="ne-row-hint">Assumption: cases where it fails are left out of the answer.</p>}
          </EquationRow>;
        })}
      </ol>
      <div className="ne-actions">
        <button onClick={() => addRow(draft.rows.length - 1)}>+ Add row</button>
        <details className="ne-examples" open={declOpen} onToggle={e => setDeclOpen(e.currentTarget.open)}>
          <summary ref={declSummary}>+ Declaration ▾</summary>
          <div role="menu" ref={declMenu}>{KEYWORDS.map(k => <button role="menuitem" key={k} onClick={() => { addDeclaration(k); setDeclOpen(false); }}>{k}</button>)}</div>
        </details>
        <details className="ne-examples" open={examplesOpen} onToggle={e => setExamplesOpen(e.currentTarget.open)}>
          <summary ref={examplesSummary}>Example ▾</summary>
          <div role="menu" ref={examplesMenu}>{EXAMPLES.map(x => <button role="menuitem" key={x.label} onClick={() => { update({ rows: [...x.rows], targets: null }); setExamplesOpen(false); }}>{x.label}</button>)}</div>
        </details>
      </div>
      <p className="ne-tip">{isTouchScreen()
        ? 'Tap a row for the maths keys · its keyboard icon hides them'
        : 'Enter to solve · Shift+Enter for a new row · / or a keyword and a space starts a declaration (/param)'}</p>
    </section>

    {bound.failure && <p className="ne-message" role="alert">{bound.failure} <button onClick={() => problemReader.retry()}>Retry</button></p>}
    {check.orderOverComplex && <p className="ne-message" role="alert">Inequalities need real numbers. <button onClick={() => update({ domain: 'real' })}>Switch to Real</button> <GuideLink article="equation-help" section="real" label="Why Real?" /></p>}
    {/* After a failed binding the rows' own errors explain it; no unknown is "missing" then (PAGE-FIX). */}
    {!blocked && check.missingTargets.length > 0 && <p className="ne-message" role="alert">{check.missingTargets.join(', ')} {check.missingTargets.length > 1 ? 'do' : 'does'} not appear in an equation row.</p>}
    {!blocked && check.needsTarget && <p className="ne-message" role="status"><span data-testid="new-equation-choose-unknown">{CHOOSE_UNKNOWN}</span> <GuideLink article="equation-help" section="names" label="Choose a name" /></p>}

    <div className="ne-actions ne-run">
      <button className="ne-primary" onClick={solve} disabled={!ready && !bound.reading}>{view.running && !view.preview ? 'Restart' : 'Solve'}</button>
      <button disabled={!view.running} onClick={() => runtime.stop(instance.id)}>Stop</button>
      <div className="ne-segmented" role="group" aria-label="Number domain">
        <button aria-pressed={draft.domain === 'real'} onClick={() => update({ domain: 'real' })}>Real</button>
        <button aria-pressed={draft.domain === 'complex'} onClick={() => update({ domain: 'complex' })}>Complex</button>
      </div>
      {view.running && !view.preview && <span role="status">Solving…</span>}
      {!view.running && !view.notice && emptyRow >= 0 && <span role="status" data-testid="new-equation-empty-row">{emptyRowNotice(emptyRow)}</span>}
      {view.notice && <span role="status">{view.notice}</span>}
    </div>

    {shownRun && <NewEquationAnswer response={response} preview={view.preview} unchecked={view.unchecked}
      style={draft.style} outdated={outdated} onStyle={style => update({ style })} onSolve={solve} />}

    {/* Beside the rows from 1000 px wide; below that, after the answer (user decision, 2026-12-06). */}
    <aside className="ne-side" aria-label="Names and problems">
      {panelNames && <NamesPanel names={panelNames} explicit={draft.targets !== null}
        onSolveFor={n => setTargets([...targets, n])} onStop={n => setTargets(targets.filter(x => x !== n))} onAutomatic={() => setTargets(null)} />}
      {lines.length > 0 && <GuideLink article="equation-help" label="Understand problems" />}
      <ProblemsPanel ref={problemsHeading} lines={lines} hiddenRules={hiddenRules} onHiddenRulesChange={onHiddenRulesChange} onGoTo={goTo} />
    </aside>

    <details className="ne-panel ne-limits-panel">
      <summary>Advanced limits</summary>
      <p>Solving stops when it reaches a limit and says which one. Work counts steps; memory counts allocation units, not bytes of RAM. Raise them for very large problems.</p>
      <div className="ne-limits">{(['work', 'allocation'] as const).map(key => <label key={key}>{LIMIT_LABELS[key]}
        <input type="number" aria-label={LIMIT_LABELS[key]} min={0} step="1" value={draft.limits[key]}
          onChange={e => { const n = Number(e.target.value); if (Number.isSafeInteger(n) && n >= 0) update({ limits: { ...draft.limits, [key]: n } }); }} /></label>)}</div>
    </details>

  </main>;
}
