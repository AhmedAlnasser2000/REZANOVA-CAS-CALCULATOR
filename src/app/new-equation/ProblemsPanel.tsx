// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
import { forwardRef, useState } from 'react';
import { hideableRule } from '../../lib/input-language/rules';
import { GuideLink } from '../shell/GuideLink';
import { inputHelp } from '../../lib/guide/content/input-rules';
import { BinderText } from './BinderText';
import { problemCounts, type ProblemLine } from './panel-model';

const MARK: Readonly<Record<ProblemLine['level'], string>> = { error: '✖', warning: '▲', hint: '•' };
const LEVEL: Readonly<Record<ProblemLine['level'], string>> = { error: 'Error', warning: 'Warning', hint: 'Hint' };
const count = (n: number, one: string, many: string) => (n === 0 ? `no ${many}` : n === 1 ? `1 ${one}` : `${n} ${many}`);

/**
 * The Problems panel (W0B-1 WIRING1 part 1b; user decisions 2026-12-05 and 2026-12-06): every problem of the last
 * reading, warnings and hints only here (errors also stay under their rows). A warning or hint line hides its rule
 * everywhere, with Undo; hidden lines show again under the "hidden" filter. Fixes are listed, not applied, until the
 * native editor (E2). The heading takes the focus for Ctrl+Shift+M.
 */
export const ProblemsPanel = forwardRef<HTMLHeadingElement, {
  readonly lines: readonly ProblemLine[];
  readonly hiddenRules: readonly string[];
  readonly onHiddenRulesChange: (hiddenRules: string[]) => void;
  readonly onGoTo: (line: ProblemLine) => void;
}>(function ProblemsPanel({ lines, hiddenRules, onHiddenRulesChange, onGoTo }, heading) {
  const [showHidden, setShowHidden] = useState(false);
  // The last hide, for its Undo: the list before it and the rule's title.
  const [undo, setUndo] = useState<{ readonly before: readonly string[]; readonly title: string } | undefined>(undefined);
  const counts = problemCounts(lines);
  const hide = (id: string) => {
    const rule = hideableRule(id);
    if (!rule || hiddenRules.includes(id)) return;
    setUndo({ before: hiddenRules, title: rule.title });
    onHiddenRulesChange([...hiddenRules, id]);
  };
  const show = (id: string) => { setUndo(undefined); onHiddenRulesChange(hiddenRules.filter(h => h !== id)); };
  const shown = lines.filter(l => !l.hidden || showHidden);

  return <section className="ne-problems" aria-labelledby="ne-problems-title" data-testid="new-equation-problems">
    <h2 id="ne-problems-title" ref={heading} tabIndex={-1}>Problems</h2>
    <p className="ne-problems-counts" data-testid="new-equation-problem-counts">
      <span data-level="error">{count(counts.error, 'error', 'errors')}</span>, <span data-level="warning">{count(counts.warning, 'warning', 'warnings')}</span>,{' '}
      <span data-level="hint">{count(counts.hint, 'hint', 'hints')}</span>
      {counts.hidden > 0 && <> · <button className="ne-link" aria-pressed={showHidden} onClick={() => setShowHidden(!showHidden)}>{counts.hidden} hidden</button></>}
    </p>
    {undo && <p className="ne-problems-undo" role="status">“{undo.title}” is hidden.{' '}
      <button className="ne-link" onClick={() => { onHiddenRulesChange([...undo.before]); setUndo(undefined); }}>Undo</button></p>}
    <ul className="ne-problems-list">
      {shown.length === 0 && <li className="ne-problems-none">No problems.</li>}
      {shown.map(l => <li key={l.key} className="ne-problem" data-level={l.level} data-hidden={l.hidden ? 'true' : undefined}>
        <span className="ne-problem-mark" aria-hidden="true">{MARK[l.level]}</span>
        <div className="ne-problem-body">
          <p className="ne-problem-text"><span className="ne-visually-hidden">{LEVEL[l.level]}: </span><BinderText text={l.message} /></p>
          {l.fixes.length > 0 && <p className="ne-problem-fixes">Fix: {l.fixes.map((f, k) => <span key={k}>{k > 0 && ' or '}<BinderText text={f} /></span>)}</p>}
          <div className="ne-problem-actions">
            <button className="ne-link" onClick={() => onGoTo(l)}>Row {l.row + 1}</button>
            {l.diagnosticId && <GuideLink article="input-help" section={inputHelp.find(g => Object.hasOwn(g.rules, l.diagnosticId!))?.id} label="Explain" />}
            {l.rule && <RuleToggle rule={l.rule} hidden={l.hidden} onHide={hide} onShow={show} />}
          </div>
        </div>
      </li>)}
    </ul>
  </section>;
});

function RuleToggle({ rule, hidden, onHide, onShow }: {
  readonly rule: NonNullable<ProblemLine['rule']>;
  readonly hidden: boolean;
  readonly onHide: (id: string) => void;
  readonly onShow: (id: string) => void;
}) {
  return hidden
    ? <button className="ne-link" onClick={() => onShow(rule.id)} title={rule.title}>Show this rule</button>
    : <button className="ne-link" onClick={() => onHide(rule.id)} title={rule.title}>Hide this rule</button>;
}
