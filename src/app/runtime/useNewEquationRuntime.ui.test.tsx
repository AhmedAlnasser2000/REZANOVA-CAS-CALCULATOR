// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { act, renderHook, waitFor } from '@testing-library/react';
import { afterAll, beforeAll, beforeEach, expect, it, vi } from 'vitest';
import { currentTabSession, openTabSession, setCurrentTabSession } from './tab-session-window';
import { useTabSession } from './useTabSession';
import { useWorkspaceInstancesRuntime } from './useWorkspaceInstancesRuntime';
import { answerOutdated, resolvedTargets, useNewEquationRuntime } from './useNewEquationRuntime';
import { blankEquationDraft, readEquationDraft } from './new-equation-drafts';
import { equationFailure, runEquationJob } from '../../lib/new-equation/runtime';
import type { EquationPreview, EquationResponse } from '../../lib/new-equation/types';
import { executeEquationWithRust as executeEquation } from '../../lib/new-equation/engine-node';
import type { RowInput } from '../../lib/input-language/contract';
import { problemReader } from '../../lib/new-equation/problem-reader';
import { equationRows } from '../../lib/new-equation/testing/latex-rows';
import { localBinding } from '../../lib/new-equation/testing/local-binding';

vi.mock('../../lib/new-equation/runtime', async importOriginal => ({ ...await importOriginal<object>(), runEquationJob: vi.fn() }));
beforeEach(() => { localStorage.clear(); sessionStorage.clear(); setCurrentTabSession(null); vi.mocked(runEquationJob).mockReset(); });
// Rows bind on the test thread (jsdom has no workers); the app binds in its worker.
beforeAll(() => problemReader.useLocal(localBinding()));
afterAll(() => problemReader.useLocal(undefined));
const math = (...rows: string[]): RowInput[] => rows.map(m => ({ math: m }));
const settings = { outputStyle: 'both' as const, approxDigits: 8 };
const unused = () => undefined;
/** The page is left and opened again. */
const openAgain = async () => { currentTabSession().leave(); setCurrentTabSession(await openTabSession()); };
function hook() {
  return renderHook(() => { const workspaces = useWorkspaceInstancesRuntime({ startTabs: () => currentTabSession().start() }); useTabSession(workspaces.state, true, unused); const equation = useNewEquationRuntime(workspaces, settings); return { workspaces, equation }; });
}

it('starts from the settings style, keeps tabs independent and restores drafts without answers', async () => {
  setCurrentTabSession(await openTabSession());
  // Equation is the starting workspace: the boot tab is an Equation tab and saving starts at once.
  const h = hook();
  const first = h.result.current.workspaces.activeInstanceId;
  expect(h.result.current.workspaces.activeInstance?.workspaceKind).toBe('new-equation');
  expect(h.result.current.equation.draftOf(first).style).toBe('both');
  const draft = { ...blankEquationDraft('both'), rows: math('x^2=a', 'a>0'), targets: ['x'], domain: 'real' as const, style: 'exact' as const };
  act(() => h.result.current.equation.change(first, draft));
  act(() => h.result.current.equation.open());
  expect(h.result.current.workspaces.activeInstanceId).not.toBe(first);
  expect(readEquationDraft(h.result.current.workspaces.activeInstance?.surfaceState).rows).toEqual(math('', ''));
  act(() => h.result.current.workspaces.focusInstance(first));
  h.unmount(); await openAgain();
  const restored = hook();
  const tabs = restored.result.current.workspaces.workspaceInstances.filter(v => v.workspaceKind === 'new-equation');
  expect(tabs).toHaveLength(2);
  expect(restored.result.current.workspaces.activeInstanceId).toBe(tabs[0].id);
  expect(readEquationDraft(tabs[0].surfaceState)).toEqual(draft);
  expect(readEquationDraft(tabs[1].surfaceState).rows).toEqual(math('', ''));
  expect(restored.result.current.equation.views).toEqual({});
  expect(runEquationJob).not.toHaveBeenCalled();
});

it('opens a further blank tab after the boot tab restored the saved drafts', async () => {
  setCurrentTabSession(await openTabSession());
  const h = hook();
  const boot = h.result.current.workspaces.activeInstanceId;
  act(() => h.result.current.equation.change(boot, { ...blankEquationDraft('both'), rows: math('x=1', '') }));
  h.unmount(); await openAgain();
  const restored = hook();
  act(() => restored.result.current.equation.open());
  const tabs = restored.result.current.workspaces.workspaceInstances.filter(v => v.workspaceKind === 'new-equation');
  expect(tabs).toHaveLength(2);
  expect(readEquationDraft(tabs[0].surfaceState).rows).toEqual(math('x=1', ''));
  expect(restored.result.current.workspaces.activeInstanceId).toBe(tabs[1].id);
});

it('sends the resolved unknowns and the settings digits; refuses inequalities over ℂ without starting a job', async () => {
  vi.mocked(runEquationJob).mockImplementation(async request => equationFailure(request, 'Fixture'));
  const h = hook();
  act(() => h.result.current.equation.open());
  const id = h.result.current.workspaces.activeInstanceId;
  act(() => h.result.current.equation.change(id, { ...blankEquationDraft(), rows: math('x^2+y^2=5', 'xy=2', 'x\\ne-1') }));
  await act(async () => { await h.result.current.equation.run(id); });
  expect(vi.mocked(runEquationJob).mock.calls[0][0]).toMatchObject({ targets: ['x', 'y'], digits: 8, domain: 'real' });
  act(() => h.result.current.equation.change(id, { ...blankEquationDraft(), rows: math('x>1'), domain: 'complex' }));
  await act(async () => { await h.result.current.equation.run(id); });
  expect(runEquationJob).toHaveBeenCalledTimes(1);
  expect(h.result.current.equation.views[id].notice).toBe('Inequalities need real numbers.');
});

it('keeps the previous answer after an edit (outdated), aborts a running job on edit and on close', async () => {
  const pending: { signal: AbortSignal; resolve: (v: EquationResponse) => void }[] = [];
  vi.mocked(runEquationJob).mockImplementation((_r, _w, _rev, _c, _o, signal) => new Promise(resolve => pending.push({ signal, resolve })));
  const h = hook();
  act(() => h.result.current.equation.open());
  const id = h.result.current.workspaces.activeInstanceId;
  const draft = { ...blankEquationDraft(), rows: math('x^2=4', '') };
  act(() => h.result.current.equation.change(id, draft));
  await act(async () => { void h.result.current.equation.run(id); });
  const answer = equationFailure({ ...equationRows(['x^2=4', '']), targets: ['x'], domain: 'real', limits: draft.limits, digits: 8 }, 'Fixture');
  await act(async () => pending[0].resolve(answer));
  expect(h.result.current.equation.views[id].response).toBe(answer);
  expect(answerOutdated(draft, answer, ['x'])).toBe(false);
  expect(answerOutdated({ ...draft, style: 'decimal' }, answer, ['x'])).toBe(false);
  expect(answerOutdated({ ...draft, rows: math('x^2=4', '', '') }, answer, ['x'])).toBe(false);
  expect(answerOutdated(draft, answer, ['y'])).toBe(true);
  const edited = { ...draft, rows: math('x^2=9', '') };
  expect(answerOutdated(edited, answer, ['x'])).toBe(true);
  await act(async () => { void h.result.current.equation.run(id); });
  act(() => h.result.current.equation.change(id, edited));
  expect(pending[1].signal.aborted).toBe(true);
  expect(h.result.current.equation.views[id].response).toBe(answer);
  await act(async () => { void h.result.current.equation.run(id); });
  act(() => h.result.current.workspaces.closeInstance(id));
  await waitFor(() => expect(pending[2].signal.aborted).toBe(true));
});

it('resolves unknowns automatically or from the chips', () => {
  const reading = localBinding().read(math('ax+b=0'));
  const lowered = reading.kind === 'ok' ? reading.lowered : undefined;
  expect(resolvedTargets({ ...blankEquationDraft(), rows: math('ax+b=0') }, lowered)).toEqual(['x']);
  expect(resolvedTargets({ ...blankEquationDraft(), rows: math('ax+b=0'), targets: ['a'] }, lowered)).toEqual(['a']);
  // A declared unknown is the automatic pick; declared parameters never are.
  const declared = localBinding().read([{ keyword: 'var', main: 'b' }, { keyword: 'param', main: 'x' }, { math: 'ax+b=0' }]);
  expect(resolvedTargets({ ...blankEquationDraft() }, declared.kind === 'ok' ? declared.lowered : undefined)).toEqual(['b']);
});

it('shows the preview while checking, then the verified answer; keeps a failed or interrupted result visible', async () => {
  const request = { ...equationRows(['x^2=4']), targets: ['x'], domain: 'real' as const, limits: blankEquationDraft().limits, digits: 8 };
  const verified = executeEquation(request);
  const snapshot = verified.presentations!.exact!;
  const preview: EquationPreview = { request, presentations: { exact: snapshot, decimal: snapshot, both: snapshot }, rowNotes: verified.rowNotes, assumptionsComplete: true };
  let deliver: (v: EquationResponse) => void = () => {}, signal: AbortSignal | undefined;
  vi.mocked(runEquationJob).mockImplementation((_r, _w, _rev, _c, _o, s, _f, onPreview) => new Promise(resolve => { signal = s; deliver = resolve; onPreview?.(preview); }));
  const h = hook();
  act(() => h.result.current.equation.open());
  const id = h.result.current.workspaces.activeInstanceId;
  act(() => h.result.current.equation.change(id, { ...blankEquationDraft(), rows: math('x^2=4') }));
  const view = () => h.result.current.equation.views[id];
  for (const ending of ['verified', 'failed', 'not-checked', 'memory', 'stopped'] as const) {
    await act(async () => { void h.result.current.equation.run(id); });
    expect(view()).toMatchObject({ preview, running: true, response: undefined });
    if (ending === 'stopped') {
      act(() => h.result.current.equation.stop(id));
      expect(signal?.aborted).toBe(true);
      expect(view()).toMatchObject({ preview, unchecked: 'cancelled', running: false });
      continue;
    }
    // The check's verdict comes in its own field; the document's text never decides the status (EQUATION-CHECK1).
    const failure = equationFailure(request, ending === 'memory' ? 'Stopped: the engine ran out of memory.' : 'verification-failed: any text');
    await act(async () => deliver(ending === 'verified' ? verified
      : ending === 'failed' ? { ...failure, check: { status: 'failed', reason: 'a solution does not satisfy the rows', at: 'x = 3' } }
        : ending === 'not-checked' ? { ...failure, check: { status: 'not-checked', reason: 'the rows are not polynomials' } } : failure));
    if (ending === 'verified') expect(view()).toMatchObject({response: verified, preview: undefined});
    else expect(view()).toMatchObject({preview, running:false, response:undefined, unchecked: {
      failed: { kind: 'failed', reason: 'At x = 3: a solution does not satisfy the rows.' },
      'not-checked': { kind: 'interrupted', reason: 'The rows are not polynomials.' },
      memory: { kind: 'interrupted', reason: 'Verification ran out of memory.' },
    }[ending] });
  }
});

it('sends the problem as read: the rows, Solve for as chosen, the limits and the binder (W0B-2 CONTRACT1)', async () => {
  vi.mocked(runEquationJob).mockImplementation(async request => executeEquation(request));
  const h = hook();
  act(() => h.result.current.equation.open());
  const id = h.result.current.workspaces.activeInstanceId;
  const rows: RowInput[] = [{ keyword: 'param', main: 'a>0' }, { math: 'x^2=a' }];
  const limits = { work: 10_000_000_000, allocation: 500_000_000_000 };
  act(() => h.result.current.equation.change(id, { ...blankEquationDraft(), rows, limits }));
  await act(async () => { await h.result.current.equation.run(id); });
  const automatic = vi.mocked(runEquationJob).mock.calls[0][0].problem!;
  expect(automatic).toMatchObject({ rows, solveFor: null, limits, binder: { contract: 'rezanova-input/bound-problem', version: 2, build: expect.stringMatching(/^rezanova-input \d/) } });
  expect(automatic.symbols.find(s => s.key === 'a')).toMatchObject({ kind: { k: 'param' }, origin: { k: 'declared', row: 0 } });
  // The answer's document stores it unchanged.
  const stored = h.result.current.equation.views[id].response?.document.primary;
  expect(stored?.kind === 'equation-outcome' && stored.problem).toEqual(automatic);
  // Solve for chosen by hand is stored as chosen.
  act(() => h.result.current.equation.change(id, { ...blankEquationDraft(), rows, limits, targets: ['a'] }));
  await act(async () => { await h.result.current.equation.run(id); });
  expect(vi.mocked(runEquationJob).mock.calls[1][0].problem?.solveFor).toEqual(['a']);
});
