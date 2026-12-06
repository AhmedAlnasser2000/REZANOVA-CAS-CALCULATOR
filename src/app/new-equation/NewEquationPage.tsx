import { useEffect, useMemo, useRef, useState, type PointerEvent } from 'react';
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
import { rowProblems } from './row-problems';
import { useBoundProblem } from './useBoundProblem';
import { problemReader } from '../../lib/new-equation/problem-reader';
import { newEquationKeyboardLayouts, symbolTooltip } from './symbols';
import '../../styles/app/new-equation.css';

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

export default function NewEquationPage({ instance, runtime }: { instance: WorkspaceInstance; runtime: NewEquationRuntime }) {
  const draft = runtime.draftOf(instance.id), view = runtime.views[instance.id] ?? {};
  const fields = useRef<(MathfieldElement | null)[]>([]);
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

  return <main className="new-equation-page" data-testid="new-equation-page">
    <header>
      <div><h1>Equation</h1><p>Equations, inequalities and systems · exact answers, each verified</p></div>
      <button onClick={runtime.open}>New tab</button>
    </header>

    <section className="ne-panel" aria-label="Rows">
      <ol className="ne-rows">
        {draft.rows.map((row, i) => {
          const problem = problems[i];
          return <EquationRow key={i} index={i} row={row} problem={problem} meanings={problemReader.meanings ?? []}
            keyboardLayouts={keyboardLayouts} mainRef={el => { fields.current[i] = el; }} onChange={next => setRow(i, next)}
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
      <p className="ne-tip">Enter to solve · Shift+Enter for a new row · / or a keyword and a space starts a declaration (/param)</p>
    </section>

    <section className="ne-panel ne-setup" aria-label="Setup">
      <div className="ne-solve-for" role="group" aria-label="Solve for">
        <span>Solve for</span>
        {targets.map(t => <span className="ne-chip" key={t}>{t}
          <button aria-label={`Stop solving for ${t}`} onClick={() => setTargets(targets.filter(x => x !== t))}>×</button></span>)}
        {names.filter(n => !targets.includes(n)).length > 0 && <select aria-label="Add an unknown" value="" onChange={e => { if (e.target.value) setTargets([...targets, e.target.value]); }}>
          <option value="">+</option>
          {names.filter(n => !targets.includes(n)).map(n => <option key={n} value={n}>{n}</option>)}
        </select>}
        {draft.targets !== null && <button className="ne-link" onClick={() => setTargets(null)}>Automatic</button>}
      </div>
      <div className="ne-segmented" role="group" aria-label="Number domain">
        <button aria-pressed={draft.domain === 'real'} onClick={() => update({ domain: 'real' })}>Real</button>
        <button aria-pressed={draft.domain === 'complex'} onClick={() => update({ domain: 'complex' })}>Complex</button>
      </div>
    </section>
    {bound.failure && <p className="ne-message" role="alert">{bound.failure} <button onClick={() => problemReader.retry()}>Retry</button></p>}
    {check.orderOverComplex && <p className="ne-message" role="alert">Inequalities need real numbers. <button onClick={() => update({ domain: 'real' })}>Switch to Real</button></p>}
    {/* After a failed binding the rows' own errors explain it; no unknown is "missing" then (PAGE-FIX). */}
    {!blocked && check.missingTargets.length > 0 && <p className="ne-message" role="alert">{check.missingTargets.join(', ')} {check.missingTargets.length > 1 ? 'do' : 'does'} not appear in an equation row.</p>}
    {!blocked && check.needsTarget && <p className="ne-message" role="status" data-testid="new-equation-choose-unknown">{CHOOSE_UNKNOWN}</p>}

    <div className="ne-actions ne-run">
      <button className="ne-primary" onClick={solve} disabled={!ready && !bound.reading}>{view.running ? 'Restart' : 'Solve'}</button>
      <button disabled={!view.running} onClick={() => runtime.stop(instance.id)}>Stop</button>
      {view.running && !view.preview && <span role="status">Solving…</span>}
      {!view.running && !view.notice && emptyRow >= 0 && <span role="status" data-testid="new-equation-empty-row">{emptyRowNotice(emptyRow)}</span>}
      {view.notice && <span role="status">{view.notice}</span>}
    </div>

    {shownRun && <NewEquationAnswer response={response} preview={view.preview} unchecked={view.unchecked} withdrawn={view.withdrawn}
      style={draft.style} outdated={outdated} onStyle={style => update({ style })} onSolve={solve} />}

    <details className="ne-panel ne-limits-panel">
      <summary>Advanced limits</summary>
      <p>Solving stops when it reaches a limit and says which one. Work counts steps; memory counts allocation units, not bytes of RAM. Raise them for very large problems.</p>
      <div className="ne-limits">{(['work', 'allocation'] as const).map(key => <label key={key}>{LIMIT_LABELS[key]}
        <input type="number" aria-label={LIMIT_LABELS[key]} min={0} step="1" value={draft.limits[key]}
          onChange={e => { const n = Number(e.target.value); if (Number.isSafeInteger(n) && n >= 0) update({ limits: { ...draft.limits, [key]: n } }); }} /></label>)}</div>
    </details>

  </main>;
}
