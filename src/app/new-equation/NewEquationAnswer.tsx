// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { useState } from 'react';
import type { OutputStyle } from '../../types/calculator';
import type { CanonicalEquationDocument } from '../../types/calculator/canonical-result-current';
import { MathStatic } from '../../components/MathStatic';
import { writeTextClipboard } from '../../lib/clipboard/system-clipboard';
import type { EquationPresentationSnapshot, EquationPreview, EquationResponse } from '../../lib/new-equation/types';
import type { UncheckedReason } from '../runtime/useNewEquationRuntime';
import { TESTED, checkMessage, verificationSummary } from '../../lib/new-equation/verification';
import { GuideExplain } from '../shell/GuideExplain';

const FAILED = 'Verification failed';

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

type Shared = { style: OutputStyle; outdated: boolean; onStyle: (style: OutputStyle) => void; onSolve: () => void };
type Props = Shared & { response?: EquationResponse; preview?: EquationPreview; unchecked?: UncheckedReason };

/**
 * The answer panel: rows from the worker's presentation (typed roles and depths), never re-derived from text.
 * Preserve the answer and assumptions if verification stops or rejects it.
 */
export function NewEquationAnswer({ response, preview, unchecked, ...shared }: Props) {
  if (preview) return <UncheckedAnswer preview={preview} unchecked={unchecked} {...shared} />;
  return response ? <CheckedAnswer response={response} {...shared} /> : null;
}

function useCopy(warning: string) {
  const [notice, setNotice] = useState('');
  const copy = (text: string, what: string) => void writeTextClipboard(text)
    .then(ok => setNotice(ok ? `${what} copied${warning}.` : 'Clipboard is unavailable.'), () => setNotice('Clipboard is unavailable.'));
  return { notice, copy };
}

function UncheckedAnswer({ preview, unchecked, style, outdated, onStyle, onSolve }: Shared & { preview: EquationPreview; unchecked?: UncheckedReason }) {
  const failed = typeof unchecked === 'object' && unchecked.kind === 'failed';
  const { notice, copy } = useCopy(unchecked ? ' — unverified answer' : ' — this answer is not checked yet');
  const shown = preview.presentations[style];
  return <section className="ne-panel ne-answer ne-unchecked" data-testid="new-equation-answer" data-outdated={outdated} data-checked={failed ? 'failed' : 'no'} aria-label="Answer">
    {outdated && <Outdated onSolve={onSolve} />}
    <div className="ne-answer-head">
      <h2>Answer <span className="ne-badge" data-testid="new-equation-unchecked">{failed ? 'Unverified' : unchecked ? 'Not checked' : 'Not checked yet'}</span></h2>
      <StyleToggle style={style} onStyle={onStyle} />
    </div>
    {failed && <p role="alert" className="ne-message"><strong>{FAILED}</strong> — {unchecked.reason} <GuideExplain message={FAILED} scope="equation" /></p>}
    <Rows shown={shown} />
    {!preview.assumptionsComplete && <AssumptionsNote />}
    {!failed && <p className="ne-checking" role="status">{typeof unchecked === 'object' ? `Not checked. ${unchecked.reason}`
      : unchecked ? UNCHECKED[unchecked] : 'Checking the answer exactly…'}</p>}
    {shown && <CopyButtons shown={shown} copy={copy} />}
    {notice && <p role="status">{notice}</p>}
  </section>;
}

function CheckedAnswer({ response, style, outdated, onStyle, onSolve }: Shared & { response: EquationResponse }) {
  const doc = response.document;
  const summary = doc.primary?.kind === 'equation-outcome' ? verificationSummary(doc as CanonicalEquationDocument) : undefined;
  const { notice, copy } = useCopy(summary?.status === 'tested' ? ` — ${TESTED.toLowerCase()}` : '');
  if (doc.primary?.kind !== 'equation-outcome') {
    return <section className="ne-panel ne-answer" data-testid="new-equation-answer" data-outdated={outdated} aria-label="Answer">
      {outdated && <Outdated onSolve={onSolve} />}
      <h2>{doc.title}</h2>
      <p role="alert" className="ne-message">{response.check
        ? <><strong>{response.check.status === 'failed' ? FAILED : 'Not checked'}</strong> — {checkMessage(response.check)}{response.check.status === 'failed' && <> <GuideExplain message={FAILED} scope="equation" /></>}</> : doc.error}</p>
    </section>;
  }
  const v6 = doc as CanonicalEquationDocument, outcome = v6.primary.outcome;
  const shown = response.presentations?.[style];
  const later = outcome.kind === 'incomplete' ? LATER[outcome.owner] ?? 'Not solved yet: this kind of problem is coming in a later update.' : undefined;
  return <section className="ne-panel ne-answer" data-testid="new-equation-answer" data-outdated={outdated} data-outcome={outcome.kind} data-checked={summary && (summary.status === 'tested' ? 'tested' : 'yes')} aria-label="Answer">
    {outdated && <Outdated onSolve={onSolve} />}
    <div className="ne-answer-head">
      <h2>{summary ? 'Answer' : 'No answer'}</h2>
      {summary && <StyleToggle style={style} onStyle={onStyle} />}
    </div>
    {later ? <div className="ne-rows-out"><p className="ne-message ne-plain">{later}</p>
      {outcome.kind === 'incomplete' && <details className="ne-technical"><summary>Technical reason</summary><p>{outcome.reason} ({outcome.owner})</p></details>}</div> : <Rows shown={shown} />}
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
    {summary && shown && <CopyButtons shown={shown} copy={copy} />}
    {notice && <p role="status">{notice}</p>}
    <p className="ne-usage">{response.elapsedMs.toFixed(0)} ms · {response.usage.work.toLocaleString()} work units</p>
  </section>;
}

function StyleToggle({ style, onStyle }: { style: OutputStyle; onStyle: (style: OutputStyle) => void }) {
  return <div className="ne-segmented" role="group" aria-label="Answer style">
    {STYLES.map(([s, label]) => <button key={s} aria-pressed={style === s} onClick={() => onStyle(s)}>{label}</button>)}
  </div>;
}

function Rows({ shown }: { shown: EquationPresentationSnapshot | undefined }) {
  return <div className="ne-rows-out">
    {shown?.rows.map((r, i) => <div key={i} className={`ne-out ne-out-${r.role}`} style={{ marginInlineStart: `${r.depth * 1.5}rem` }}>
      {r.role === 'message' ? <p className="ne-message ne-plain">{r.text}</p> : <MathStatic className="ne-math" latex={r.latex} block normalizeDisplay={false} />}
    </div>)}
  </div>;
}

function CopyButtons({ shown, copy }: { shown: EquationPresentationSnapshot; copy: (text: string, what: string) => void }) {
  return <div className="ne-actions">
    <button onClick={() => copy(shown.copyLatex, 'LaTeX')}>Copy LaTeX</button>
    <button onClick={() => copy(shown.plainText, 'Text')}>Copy text</button>
  </div>;
}

function AssumptionsNote() {
  return <p className="ne-note">Some cases could not be checked against the assumptions and are shown as they are.</p>;
}

function Outdated({ onSolve }: { onSolve: () => void }) {
  return <p className="ne-outdated" role="status">Answer is for the previous problem — <button onClick={onSolve}>Solve again</button></p>;
}
