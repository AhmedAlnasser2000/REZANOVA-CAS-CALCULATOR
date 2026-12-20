// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { GuideLink } from '../shell/GuideLink';
import { GuideExplain } from '../shell/GuideExplain';
import { writeTextClipboard } from '../../lib/clipboard/system-clipboard';
import { Fragment, useMemo, useRef, useState } from 'react';
import type { MathfieldElement } from 'mathlive';
import { MathEditor } from '../../components/MathEditor';
import { MathStatic } from '../../components/MathStatic';
import type { WorkspaceInstance } from '../runtime/workspace-instances';
import type { NewIntegrationRuntime } from '../runtime/useNewIntegrationRuntime';
import { readIntegrationDraft, readFormulaView } from '../runtime/new-integration-drafts';
import { MAX_INTEGRATION_ARTIFACT_BYTES, type IntegrationLimits } from '../../lib/calculus/new-integration/types';
import { readIntegrationPresentation } from '../../lib/result-contract/integration-presentation';
import { useRevealOnPhone } from '../../lib/device/useRevealOnPhone';
import '../../styles/app/new-integration.css';

function checkStatus(reason?: string) {
  if (!reason) return 'Not checked yet. Verification is in progress.';
  if (reason === 'memory') return 'Not checked. Verification ran out of memory.';
  if (reason === 'cancelled') return 'Not checked: verification was stopped.';
  return `Not checked: verification stopped (${reason}).`;
}

export default function NewIntegrationPage({instance, runtime}: {instance: WorkspaceInstance; runtime: NewIntegrationRuntime}) {
  const editor = useRef<MathfieldElement>(null), file = useRef<HTMLInputElement>(null);
  const importAction = useRef<'open' | 'verify'>('open');
  const [notice, setNotice] = useState('');
  const draft = readIntegrationDraft(instance.surfaceState), view = runtime.views[instance.id] ?? {};
  const result = view.response, doc = result?.document, preview = view.preview;
  const resultSection = useRef<HTMLElement>(null);
  useRevealOnPhone(resultSection, {running: Boolean(view.running), shown: Boolean(doc || preview)});
  const shownRequest = preview?.request ?? result?.request;
  const earlier = shownRequest && (shownRequest.source !== draft.source || JSON.stringify(shownRequest.limits) !== JSON.stringify(draft.limits));
  const presentation = useMemo(() => {
    if(preview){const p=preview.presentation;return {...p,expanded:()=>p.full,copy:()=>p.copy,expansionUnavailable:()=>p.expansionUnavailable,
      explanation:'The solver proposes that no elementary antiderivative exists. This conclusion is unverified.'};}
    return doc ? readIntegrationPresentation(doc) : undefined;
  }, [doc,preview]);
  const formulaView = readFormulaView(instance.surfaceState);
  const latex = presentation && (formulaView === 'full' ? presentation.expanded() : presentation.compact);
  const changeSource = (source: string) => {
    setNotice('');
    runtime.change(instance.id, {...draft, source});
  };
  function insertIntegral() {
    const field = editor.current;
    if (field && !field.selectionIsCollapsed) {
      field.insert(`\\int ${field.getValue(field.selection, 'latex')}\\,d\\placeholder{}`); changeSource(field.getValue('latex')); field.focus();
    } else {changeSource(`\\int ${draft.source || '\\placeholder{}'}\\,d\\placeholder{}`); field?.focus();}
  }
  function copyAnswer() {
    try {if (presentation) void writeTextClipboard(presentation.copy()).then(ok => setNotice(ok ? preview ? 'Copied — this answer is not checked.' : presentation.negative ? 'Conclusion copied.' : 'LaTeX copied.' : 'Clipboard is unavailable.'), () => setNotice('Clipboard is unavailable.'));}
    catch (e) {setNotice(e instanceof Error ? e.message : 'Copy is unavailable.');}
  }
  function exportArtifact() {
    if (!result?.artifact) return;
    const url = URL.createObjectURL(new Blob([result.artifact], {type: 'application/json'}));
    const a = document.createElement('a'); a.href = url; a.download = 'new-integration.json'; a.click(); setTimeout(() => URL.revokeObjectURL(url), 1000);
  }
  async function importFile(input: File | undefined) {
    if (!input) return;
    if (input.size > MAX_INTEGRATION_ARTIFACT_BYTES) {setNotice('Artifact exceeds 16 MiB.'); return;}
    try {const text = await input.text(); await runtime.run(instance.id, text, importAction.current);}
    catch (e) {setNotice(e instanceof Error ? e.message : 'Import failed.');}
  }
  const beginImport = (action: 'open' | 'verify') => {importAction.current = action; setNotice(''); file.current?.click();};
  return <main className="new-integration-page" data-testid="new-integration-page">
    <header><div><h1>New Integration</h1><p>Exact rational and exponential integration · editable mathematical expressions</p></div><GuideLink article="integrate" /><button onClick={runtime.open}>New tab</button></header>
    <section className="ni-editor" aria-label="Integral expression">
      <MathEditor ref={editor} value={draft.source} onChange={changeSource} onSubmit={() => void runtime.run(instance.id)}
        onPasteCanonicalize={text => text} placeholder="Enter an integral with its differential" dataTestId="new-integration-editor" />
      <div className="ni-actions"><button onClick={insertIntegral}>Insert Integral</button>
        <button onClick={() => changeSource('\\int \\frac{1}{x^2+1}\\,dx')}>Example</button>
        <button className="ni-primary" onClick={() => void runtime.run(instance.id)}>{view.phase === 'solving' ? 'Restart' : 'Integrate'}</button>
        <button disabled={!view.running} onClick={() => runtime.stop(instance.id)}>Stop</button></div>
      <p>Executes one indefinite integral of a rational expression in the variable and one exponential family. The differential selects the variable.</p>
    </section>
    <details className="ni-panel"><summary>Advanced execution limits</summary><p>Work and cumulative allocation count execution activity; they do not measure free RAM. Limits must be finite integers.</p>
      <div className="ni-limits">{(['work', 'allocation'] as const).map(key => <label key={key}>{({work: 'Work', allocation: 'Cumulative allocation'} satisfies Record<keyof IntegrationLimits, string>)[key]}
        <input type="number" aria-label={key} min={0} step="1" value={draft.limits[key]}
          onChange={e => {const n = Number(e.target.value); if (Number.isSafeInteger(n) && n >= 0) runtime.change(instance.id, {...draft, limits: {...draft.limits, [key]: n}});}} /></label>)}</div>
    </details>
    <div className="ni-actions"><button onClick={() => beginImport('open')}>Open saved problem</button><button onClick={() => beginImport('verify')}>Verify against current problem</button>
      <input ref={file} data-testid="integration-artifact-file" type="file" accept=".json,application/json" hidden onChange={e => {void importFile(e.target.files?.[0]); e.target.value = '';}} /></div>
    {(notice || view.notice) && <p role="status">{notice || view.notice}<GuideExplain message={notice || view.notice || ''} scope="integration" /></p>}
    {view.running && <p role="status">{view.phase==='exporting'?'Preparing the downloadable saved-problem file…':view.phase==='checking'?'Checking the answer exactly…':'Computing the answer…'}</p>}
    {(doc || preview) && <section ref={resultSection} className="ni-panel ni-result" data-testid="integration-result" data-checked={preview?(view.verificationFailure?'failed':'no'):doc?.outcomeKind==='error'?undefined:'yes'} aria-label="Integration result">
      <h2>{preview ? preview.presentation.negative?'Proposed non-elementarity':'Antiderivative' : doc?.title}{preview && <span className="ni-unchecked-badge" data-testid="integration-unchecked">{view.verificationFailure?'Unverified':view.unchecked?'Not checked':'Not checked yet'}</span>}</h2>
      {earlier && <p>Result for an earlier request:</p>}
      {earlier && <MathStatic className="ni-math" latex={shownRequest?.source} block normalizeDisplay={false} />}
      {!preview && doc?.outcomeKind === 'error' ? <p role="alert">{doc.error}<GuideExplain message={doc.title} scope="integration" fallbackArticle="integration-help" /></p> : <>
        {preview && (view.verificationFailure
          ? <p role="alert"><strong>Verification failed</strong> — {view.verificationFailure} <GuideExplain message="Verification failed" scope="integration" /></p>
          : <p role="status">{checkStatus(view.unchecked)}</p>)}
        {presentation?.negative ? <p>{presentation.explanation}</p> : <p>{preview?'Formal local complex primitive · unverified.':'Verified · formal local complex primitive.'} Logarithm choices differ locally by constants.</p>}
        {presentation && <div className="ni-formal-answer">
          <MathStatic className="ni-math" block normalizeDisplay={false} latex={latex} />
          {(presentation.terms.length > 0 || presentation.generatorDefinition) && <>
            <button aria-pressed={formulaView === 'full'} onClick={() => runtime.setFormulaView(instance.id, formulaView === 'full' ? 'compact' : 'full')}>
              {formulaView === 'full' ? 'Show compact formula' : 'Show full formula'}</button>
            {formulaView === 'compact' && presentation.generatorDefinition && <MathStatic className="ni-math" block normalizeDisplay={false} latex={presentation.generatorDefinition} />}
            {(formulaView === 'compact' || presentation.expansionUnavailable()) && presentation.terms.map((t, i) => <div className="ni-term" key={i}>
              <MathStatic className="ni-math" block normalizeDisplay={false} latex={t.definition} />
              <MathStatic className="ni-math" block normalizeDisplay={false} latex={t.modulus} />
              <MathStatic className="ni-math" block normalizeDisplay={false} latex={t.argument} />
            </div>)}
            {presentation.terms.length > 0 && <p>Every distinct root is included once. No root ordering or principal logarithm is selected.</p>}
          </>}
          {presentation.expansionUnavailable() && <><p role="status">{presentation.expansionUnavailable()}</p><MathStatic className="ni-math" block normalizeDisplay={false} latex={presentation.fallbackDefinition} /></>}
        </div>}
        <div className="ni-actions"><button onClick={copyAnswer}>{presentation?.negative ? 'Copy conclusion' : 'Copy LaTeX'}</button>
          <button disabled={!!preview || !result?.artifact} onClick={exportArtifact}>Export derivation</button></div>
        {!preview && result?.exportUnavailable && <p role="status">{result.exportUnavailable}<GuideExplain message={result.exportUnavailable} scope="integration" /></p>}
        <details><summary>Conditions</summary>
          {presentation?.conditions.length === 0 && <p>No nontrivial restrictions.</p>}
          {presentation?.conditions.map((c, i) => <div className="ni-condition" key={i}><span>{c.origins.map((origin, j) => <Fragment key={origin}>{j > 0 && ' · '}<span>{origin}</span></Fragment>)}</span><MathStatic className="ni-math" latex={c.latex} block normalizeDisplay={false} /></div>)}
          <details><summary>Original condition entries</summary>{presentation?.originals.map((c, i) => <div className="ni-condition" key={i}><span>{c.origins.join(' · ')}</span><MathStatic className="ni-math" latex={c.latex} block normalizeDisplay={false} /></div>)}</details>
        </details>
        {!preview && <details><summary>Verification details</summary><ul>{result?.checks.map(c => <li key={c}>{c}</li>)}</ul><p>{result?.elapsedMs.toFixed(1)} ms · {result?.usage.work.toLocaleString()} work · {result?.usage.allocation.toLocaleString()} cumulative allocation units</p></details>}
      </>}
    </section>}
  </main>;
}
