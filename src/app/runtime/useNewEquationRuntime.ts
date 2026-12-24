// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { useCallback, useEffect, useRef, useState } from 'react';
import type { OutputStyle } from '../../types/calculator';
import type { RowInput } from '../../lib/input-language/contract';
import { automaticTargets, type LoweredProblem } from '../../lib/new-equation/bridge';
import { problemReader, type ProblemReading } from '../../lib/new-equation/problem-reader';
import { checkRows, isBlankLatex, isEmptyDeclaration } from '../../lib/new-equation/rows';
import { MEMORY_STOPPED } from '../../lib/new-equation/engine';
import { equationFailure, runEquationJob } from '../../lib/new-equation/runtime';
import { warmEquationEngine } from '../../lib/new-equation/engine-pool';
import type { EquationDraft, EquationPreview, EquationRequest, EquationResponse } from '../../lib/new-equation/types';
import { problemRecord } from '../../lib/new-equation/problem-record';
import { checkMessage } from '../../lib/new-equation/verification';
import { blankEquationDraft, loadEquationDrafts, readEquationDraft, saveEquationDrafts } from './new-equation-drafts';
import type { useWorkspaceInstancesRuntime } from './useWorkspaceInstancesRuntime';
import { workspaceInstanceRuntimeContext } from './workspace-instances';

export type UncheckedReason = 'cancelled' | 'work' | 'allocation' | 'result-size'
  | { kind: 'failed' | 'interrupted'; reason: string };
// The solver's preview owns the display until a checked result replaces it.
type EquationViewState = {
  response?: EquationResponse; preview?: EquationPreview; unchecked?: UncheckedReason; running?: boolean; notice?: string;
};
export interface EquationSettings { readonly outputStyle: OutputStyle; readonly approxDigits: number }

/** The unknowns a draft solves for: the user's chips, or the automatic pick from its bound rows. */
export function resolvedTargets(draft: EquationDraft, lowered: LoweredProblem | undefined): string[] {
  return draft.targets ?? (lowered ? automaticTargets(lowered) : []);
}

const filled = (rows: readonly RowInput[]) => rows.filter(r => !('math' in r) || !isBlankLatex(r.math));

/** Whether an answer was computed for different rows, unknowns or numbers than the draft (solving for `targets`) now holds. */
export function answerOutdated(draft: EquationDraft, response: { request: EquationRequest } | undefined, targets: readonly string[]): boolean {
  if (!response) return false;
  const r = response.request;
  return JSON.stringify(filled(r.input)) !== JSON.stringify(filled(draft.rows)) || JSON.stringify(r.targets) !== JSON.stringify(targets) || r.domain !== draft.domain;
}

/** What an empty Solve-for list asks for (PAGE-FIX: removing the last chip leaves the list empty, never Automatic). */
export const CHOOSE_UNKNOWN = 'Choose an unknown to solve for.';
/** An empty declaration row, named beside Solve rather than under the row (PAGE-FIX). */
export const emptyRowNotice = (index: number) => `Row ${index + 1} is empty.`;

/** What blocks Solve in a reading, as one notice; undefined when the rows can be solved. */
export function blockedNotice(reading: ProblemReading, targets: readonly string[], domain: EquationDraft['domain'], rows: readonly RowInput[] = []): string | undefined {
  if (reading.kind === 'failed') return reading.message;
  if (reading.problem.blocked || reading.lowered.refusals.length > 0) {
    const empty = rows.findIndex(isEmptyDeclaration);
    return empty >= 0 ? emptyRowNotice(empty) : 'Fix the marked rows first.';
  }
  const check = checkRows(reading.lowered.rows, targets, domain);
  if (check.ready) return undefined;
  if (check.orderOverComplex) return 'Inequalities need real numbers.';
  if (check.needsTarget) return CHOOSE_UNKNOWN;
  if (check.missingTargets.length) return `${check.missingTargets.join(', ')} ${check.missingTargets.length > 1 ? 'do' : 'does'} not appear in an equation row.`;
  if (!reading.lowered.rows.some(r => !r.declared)) return 'Enter an equation or inequality.';
  return 'Fix the marked rows first.';
}

/**
 * New Equation tabs: drafts per tab (restored on return, answers never stored), one Rust engine run per tab, Stop,
 * and cancellation when a tab closes. Nothing recomputes on its own: an edit leaves the previous answer, outdated.
 */
export function useNewEquationRuntime(workspaces: ReturnType<typeof useWorkspaceInstancesRuntime>, settings: EquationSettings) {
  const current = useRef(workspaces);
  current.current = workspaces;
  const settingsRef = useRef(settings);
  settingsRef.current = settings;
  const [views, setViews] = useState<Record<string, EquationViewState>>({});
  const [entered, setEntered] = useState(false);
  const enteredRef = useRef(false);
  const jobs = useRef(new Map<string, AbortController>()), revisions = useRef(new Map<string, number>());
  const setView = useCallback((id: string, patch: Partial<EquationViewState>) => setViews(v => ({ ...v, [id]: { ...v[id], ...patch } })), []);
  const find = (id: string) => current.current.workspaceInstances.find(v => v.id === id);

  // The Rust engine loads while an Equation tab is open, so the first Solve does not wait for it (W0C-2 PARITY1).
  const hasEquationTab = workspaces.workspaceInstances.some(v => v.workspaceKind === 'new-equation');
  useEffect(() => { if (hasEquationTab) warmEquationEngine(); }, [hasEquationTab]);

  // A preview still being verified when its run ends without a verdict stays shown, marked as not checked.
  const leaveUnchecked = useCallback((id: string, reason: UncheckedReason) =>
    setViews(v => (v[id]?.preview && !v[id]?.unchecked ? { ...v, [id]: { ...v[id], unchecked: reason } } : v)), []);

  const stop = useCallback((id: string) => {
    jobs.current.get(id)?.abort();
    jobs.current.delete(id);
    setView(id, { running: false, notice: 'Stopped.' });
    leaveUnchecked(id, 'cancelled');
  }, [setView, leaveUnchecked]);

  // Equation is the starting workspace (EQUATION-RECONSTRUCTION-CLOSEOUT1 PR B): the boot tab restores the saved drafts
  // (the first fills it, the rest open beside it) and saving starts at once, without waiting for open().
  useEffect(() => {
    const boot = current.current.activeInstance;
    if (enteredRef.current || boot?.workspaceKind !== 'new-equation') return;
    enteredRef.current = true;
    setEntered(true);
    const [first, ...rest] = loadEquationDrafts(localStorage);
    if (!first) return;
    current.current.updateInstanceSurfaceState(boot.id, { ...first.draft });
    current.current.renameInstance(boot.id, first.title);
    if (rest.length) {
      current.current.createNewEquationTabs(rest.map(v => ({ title: v.title, state: { ...v.draft } })));
      current.current.focusInstance(boot.id);
    }
  }, []);

  const open = useCallback(() => {
    if (!enteredRef.current) {
      enteredRef.current = true;
      setEntered(true);
      const saved = loadEquationDrafts(localStorage);
      if (saved.length) { current.current.createNewEquationTabs(saved.map(v => ({ title: v.title, state: { ...v.draft } }))); return; }
    }
    current.current.createNewEquationTabs([{ title: 'Equation', state: { ...blankEquationDraft(settingsRef.current.outputStyle) } }]);
  }, []);

  const draftOf = useCallback((id: string) => readEquationDraft(find(id)?.surfaceState, settingsRef.current.outputStyle), []);

  const change = useCallback((id: string, draft: EquationDraft) => {
    const before = draftOf(id);
    const affectsRun = JSON.stringify({ ...before, style: '' }) !== JSON.stringify({ ...draft, style: '' });
    if (affectsRun && jobs.current.has(id)) {
      jobs.current.get(id)?.abort();
      jobs.current.delete(id);
      revisions.current.set(id, (revisions.current.get(id) ?? 0) + 1);
      setView(id, { running: false });
      leaveUnchecked(id, 'cancelled');
    }
    current.current.updateInstanceSurfaceState(id, { ...draft });
    if (affectsRun) setView(id, { notice: undefined });
  }, [draftOf, setView, leaveUnchecked]);

  const run = useCallback(async (id: string) => {
    const instance = find(id);
    if (!instance) return;
    const workspace = workspaceInstanceRuntimeContext(instance);
    if (!workspace) return;
    const draft = draftOf(id);
    if (jobs.current.has(id)) {
      jobs.current.get(id)?.abort();
      leaveUnchecked(id, 'cancelled');
    }
    const abort = new AbortController();
    jobs.current.set(id, abort);
    const release = () => {
      problemReader.release(`${id}:solve`);
      if (jobs.current.get(id) === abort) { jobs.current.delete(id); setView(id, { running: false }); }
    };
    // Rows typed just before Solve may still be read in the reader's worker; an edit or Stop abandons the wait.
    setView(id, { running: true, notice: undefined });
    let reading: ProblemReading;
    try {
      reading = await problemReader.read(`${id}:solve`, draft.rows, abort.signal);
    } catch {
      release();
      return;
    }
    const targets = resolvedTargets(draft, reading.kind === 'ok' ? reading.lowered : undefined);
    const blocked = blockedNotice(reading, targets, draft.domain, draft.rows);
    if (blocked || reading.kind !== 'ok') {
      release();
      setView(id, { notice: blocked });
      return;
    }
    const revision = (revisions.current.get(id) ?? 0) + 1;
    revisions.current.set(id, revision);
    const request: EquationRequest = {
      rows: [...reading.lowered.rows], input: draft.rows.map(r => ({ ...r })), targets, domain: draft.domain, limits: { ...draft.limits }, digits: settingsRef.current.approxDigits,
      // The problem as read, stored in the answer (W0B-2 CONTRACT1): Solve for as chosen, null when automatic.
      problem: problemRecord(reading.problem, draft.rows, draft.targets, draft.limits, reading.build),
    };
    let previewed = false;
    const settle = (response: EquationResponse) => setViews(v => {
      const now = v[id] ?? {}, primary = response.document.primary;
      const outcome = primary?.kind === 'equation-outcome' ? primary.outcome : undefined;
      if (previewed && now.preview && response.document.outcomeKind !== 'success') {
        const reason = response.document.error || response.document.title;
        // The check's own verdict (EQUATION-CHECK1). A trap or an exhausted worker gives none.
        const { check } = response;
        const unchecked: UncheckedReason = outcome?.kind === 'stopped' ? outcome.stop
          : check ? { kind: check.status === 'failed' ? 'failed' : 'interrupted', reason: checkMessage(check) }
            : { kind: 'interrupted', reason: reason === MEMORY_STOPPED ? 'Verification ran out of memory.' : reason };
        return { ...v, [id]: { ...now, unchecked } };
      }
      return { ...v, [id]: { ...now, response, preview: undefined, unchecked: undefined } };
    });
    setView(id, { preview: undefined, unchecked: undefined });
    try {
      const result = await runEquationJob(request, workspace, revision, () => revisions.current.get(id) ?? 0,
        () => current.current.workspaceInstances.some(v => v.id === id), abort.signal, undefined,
        preview => {
          if (abort.signal.aborted || jobs.current.get(id) !== abort) return;
          previewed = true;
          setView(id, { preview, response: undefined, unchecked: undefined });
        });
      if (result && !abort.signal.aborted) settle(result);
      else if (previewed && !abort.signal.aborted) leaveUnchecked(id, 'cancelled');
    } catch (e) {
      if (!abort.signal.aborted && current.current.workspaceInstances.some(v => v.id === id)) {
        settle(equationFailure(request, e instanceof Error ? e.message : String(e)));
      }
    } finally {
      release();
    }
  }, [draftOf, setView, leaveUnchecked]);

  useEffect(() => {
    const ids = new Set(workspaces.workspaceInstances.map(v => v.id));
    for (const [id, job] of jobs.current) if (!ids.has(id)) { job.abort(); jobs.current.delete(id); revisions.current.delete(id); }
    setViews(previous => {
      const removed = Object.keys(previous).filter(id => !ids.has(id));
      if (!removed.length) return previous;
      const next = { ...previous };
      for (const id of removed) delete next[id];
      return next;
    });
    if (!entered) return;
    try {
      saveEquationDrafts(localStorage, workspaces.workspaceInstances.filter(v => v.workspaceKind === 'new-equation')
        .map(v => ({ title: v.title, draft: readEquationDraft(v.surfaceState, settingsRef.current.outputStyle) })));
    } catch (e) {
      setView(workspaces.activeInstanceId, { notice: e instanceof Error ? e.message : 'Drafts cannot be saved here.' });
    }
  }, [entered, workspaces.workspaceInstances, workspaces.activeInstanceId, setView]);

  useEffect(() => {
    const running = jobs.current;
    return () => { for (const job of running.values()) job.abort(); running.clear(); };
  }, []);

  return { views, open, change, run, stop, draftOf };
}
export type NewEquationRuntime = ReturnType<typeof useNewEquationRuntime>;
