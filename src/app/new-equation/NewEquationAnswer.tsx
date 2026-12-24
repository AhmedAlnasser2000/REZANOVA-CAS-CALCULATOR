// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { useState, type ReactNode } from 'react';
import type { OutputStyle } from '../../types/calculator';
import type { CanonicalEquationDocument } from '../../types/calculator/canonical-result-current';
import { MathStatic } from '../../components/MathStatic';
import { writeTextClipboard } from '../../lib/clipboard/system-clipboard';
import type { EquationPresentationSnapshot, EquationPreview, EquationResponse } from '../../lib/new-equation/types';
import type { UncheckedReason } from '../runtime/useNewEquationRuntime';
import { TESTED, checkMessage, verificationSummary } from '../../lib/new-equation/verification';
import { GuideExplain } from '../shell/GuideExplain';
import { AnswerRows } from './AnswerRows';

const FAILED = 'Verification failed';
/** The engine's title for an answer over the size limit; the Guide explains it. */
const TOO_LARGE = 'Solved, but too large to show';

const STYLES: readonly [OutputStyle, string][] = [['exact', 'Exact'], ['decimal', 'Decimal'], ['both', 'Both']];
/** Plain words for the gate that will decide an unsolved problem (from the typed `incomplete.owner`). */
const LATER: Readonly<Record<string, string>> = {
  'EQUATION-CERTIFIED-NUMERICS1': 'Not solved yet: no certified method covers this equation yet. If it has infinitely many solutions, add a row such as −10 ≤ x ≤ 0 to search a range.',
  'EQUATION-SEMIALGEBRAIC1': 'Not solved yet: inequalities inside a system are coming in a later update.',
};

const UNCHECKED: Readonly<Record<Extract<UncheckedReason, string>, string>> = {
  cancelled: 'Not checked: verification was stopped.',
  work: 'Not checked: the work limit was reached while verifying.',
  allocation: 'Not checked: the memory limit was reached while verifying.',
  'result-size': 'Not checked: the checked answer is too large to show.',
};

type Props = {
  style: OutputStyle; outdated: boolean; onStyle: (style: OutputStyle) => void; onSolve: () => void;
  response?: EquationResponse; preview?: EquationPreview; unchecked?: UncheckedReason;
};
/** What the panel shows: an answer not checked yet, or the checked one. */
type View = {
  attributes: Record<`data-${string}`, string | undefined>;
  className?: string;
  /** Added to "copied". */
  copyWarning: string;
  title: ReactNode;
  /** Whether the style can be chosen and the answer copied. */
  answer: boolean;
  shown?: EquationPresentationSnapshot;
  above?: ReactNode;
  /** In place of the rows. */
  instead?: ReactNode;
  below?: ReactNode;
  last?: ReactNode;
};

/**
 * The answer panel: rows from the worker's presentation (typed roles and depths), never re-derived from text.
 * Preserve the answer and assumptions if verification stops or rejects it. The checked answer takes over the rows that
 * its preview has drawn, so that nothing is drawn twice and the page does not jump.
 */
export function NewEquationAnswer({ response, preview, unchecked, style, outdated, onStyle, onSolve }: Props) {
  const [copied, setCopied] = useState<{ of: unknown; text: string }>();
  const of = preview ? `${typeof unchecked === 'object' ? unchecked.kind : unchecked}` : response;
  const view = preview ? uncheckedView(preview, unchecked, style) : response && checkedView(response, style);
  if (!view) return null;
  const { shown } = view;
  const copy = (text: string, what: string) => void writeTextClipboard(text)
    .then(ok => setCopied({ of, text: ok ? `${what} copied${view.copyWarning}.` : 'Clipboard is unavailable.' }), () => setCopied({ of, text: 'Clipboard is unavailable.' }));
  return <section className={`ne-panel ne-answer ${view.className ?? ''}`.trim()} data-testid="new-equation-answer" data-outdated={outdated} {...view.attributes} aria-label="Answer">
    {outdated && <Outdated onSolve={onSolve} />}
    <div className="ne-answer-head">
      <h2>{view.title}</h2>
      {view.answer && <StyleToggle style={style} onStyle={onStyle} />}
    </div>
    {view.above}
    {view.instead ?? <AnswerRows shown={shown} />}
    {view.below}
    {view.answer && shown && <div className="ne-actions">
      <button onClick={() => copy(shown.copyLatex, 'LaTeX')}>Copy LaTeX</button>
      <button onClick={() => copy(shown.plainText, 'Text')}>Copy text</button>
    </div>}
    {copied && copied.of === of && <p role="status">{copied.text}</p>}
    {view.last}
  </section>;
}

function uncheckedView(preview: EquationPreview, unchecked: UncheckedReason | undefined, style: OutputStyle): View {
  const failed = typeof unchecked === 'object' && unchecked.kind === 'failed';
  return {
    attributes: { 'data-checked': failed ? 'failed' : 'no' },
    className: 'ne-unchecked',
    copyWarning: unchecked ? ' — unverified answer' : ' — this answer is not checked yet',
    title: <>Answer <span className="ne-badge" data-testid="new-equation-unchecked">{failed ? 'Unverified' : unchecked ? 'Not checked' : 'Not checked yet'}</span></>,
    answer: true,
    shown: preview.presentations[style],
    above: failed && <p role="alert" className="ne-message"><strong>{FAILED}</strong> — {unchecked.reason} <GuideExplain message={FAILED} scope="equation" /></p>,
    below: <>
      {!preview.assumptionsComplete && <AssumptionsNote />}
      {!failed && <p className="ne-checking" role="status">{typeof unchecked === 'object' ? `Not checked. ${unchecked.reason}`
        : unchecked ? UNCHECKED[unchecked] : 'Checking the answer exactly…'}</p>}
    </>,
  };
}

function checkedView(response: EquationResponse, style: OutputStyle): View {
  const doc = response.document;
  if (doc.primary?.kind !== 'equation-outcome') {
    return { attributes: {}, copyWarning: '', title: doc.title, answer: false,
      instead: <p role="alert" className="ne-message">{response.check
        ? <><strong>{response.check.status === 'failed' ? FAILED : 'Not checked'}</strong> — {checkMessage(response.check)}{response.check.status === 'failed' && <> <GuideExplain message={FAILED} scope="equation" /></>}</>
        : <>{doc.error}{doc.title === TOO_LARGE && <> <GuideExplain message={TOO_LARGE} scope="equation" /></>}</>}</p> };
  }
  const v6 = doc as CanonicalEquationDocument, outcome = v6.primary.outcome;
  const summary = verificationSummary(v6);
  const later = outcome.kind === 'incomplete' ? LATER[outcome.owner] ?? 'Not solved yet: this kind of problem is coming in a later update.' : undefined;
  return {
    attributes: { 'data-outcome': outcome.kind, 'data-checked': summary && (summary.status === 'tested' ? 'tested' : 'yes') },
    copyWarning: summary?.status === 'tested' ? ` — ${TESTED.toLowerCase()}` : '',
    title: summary ? 'Answer' : 'No answer',
    answer: !!summary,
    shown: response.presentations?.[style],
    instead: later && <div className="ne-rows-out"><p className="ne-message ne-plain">{later}</p>
      {outcome.kind === 'incomplete' && <details className="ne-technical"><summary>Technical reason</summary><p>{outcome.reason} ({outcome.owner})</p></details>}</div>,
    below: <>
      {!response.assumptionsComplete && <AssumptionsNote />}
      {summary && <details className="ne-verified" data-testid="new-equation-verified" data-status={summary.status}>
        <summary>{summary.status === 'verified' && <span aria-hidden="true">✓ </span>}{summary.headline}</summary>
        <p>{summary.detail}</p>
      </details>}
      {summary && <details className="ne-conditions">
        <summary>Conditions used</summary>
        {response.domainConditions.length === 0 ? <p>No restrictions: every expression is defined everywhere.</p>
          : <>
            <p>Where the expressions are defined; the engine applies these automatically.</p>
            {response.domainConditions.map((c, i) => <MathStatic key={i} className="ne-math" latex={c.latex} block normalizeDisplay={false} />)}
          </>}
      </details>}
    </>,
    last: <p className="ne-usage">{response.elapsedMs.toFixed(0)} ms · {response.usage.work.toLocaleString()} work units</p>,
  };
}

function StyleToggle({ style, onStyle }: { style: OutputStyle; onStyle: (style: OutputStyle) => void }) {
  return <div className="ne-segmented" role="group" aria-label="Answer style">
    {STYLES.map(([s, label]) => <button key={s} aria-pressed={style === s} onClick={() => onStyle(s)}>{label}</button>)}
  </div>;
}

function AssumptionsNote() {
  return <p className="ne-note">Some cases could not be checked against the assumptions and are shown as they are.</p>;
}

function Outdated({ onSolve }: { onSolve: () => void }) {
  return <p className="ne-outdated" role="status">Answer is for the previous problem — <button onClick={onSolve}>Solve again</button></p>;
}
