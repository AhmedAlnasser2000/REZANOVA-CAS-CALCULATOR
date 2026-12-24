// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { useCallback, useEffect, useRef, useState } from 'react';
import { runIntegrationJob } from '../../lib/calculus/new-integration/runtime';
import { warmIntegrationEngine } from '../../lib/calculus/new-integration/engine-pool';
import { integrationError } from '../../lib/calculus/new-integration/error';
import type { IntegrationDraft, IntegrationResponse, IntegrationPreview } from '../../lib/calculus/new-integration/types';
import { loadIntegrationDrafts, readIntegrationDraft, readFormulaView, saveIntegrationDrafts, type FormulaView } from './new-integration-drafts';
import type { useWorkspaceInstancesRuntime } from './useWorkspaceInstancesRuntime';
import { workspaceInstanceRuntimeContext } from './workspace-instances';
type IntegrationViewState = {response?: IntegrationResponse; preview?: IntegrationPreview; unchecked?: string; verificationFailure?: string; phase?: 'solving' | 'checking' | 'exporting'; running?: boolean; notice?: string};
export function useNewIntegrationRuntime(workspaces: ReturnType<typeof useWorkspaceInstancesRuntime>) {
  const current = useRef(workspaces); current.current = workspaces;
  const [views, setViews] = useState<Record<string, IntegrationViewState>>({});
  const [entered, setEntered] = useState(false);
  const enteredRef = useRef(false);
  const jobs = useRef(new Map<string, AbortController>()), revisions = useRef(new Map<string, number>());
  const setView = useCallback((id: string, patch: Partial<IntegrationViewState>) => setViews(v => ({...v, [id]: {...v[id], ...patch}})), []);
  const stop = useCallback((id: string) => {
    jobs.current.get(id)?.abort(); jobs.current.delete(id);
    setViews(v => ({...v,[id]:{...v[id],running:false,phase:undefined,notice:'Stopped.',
      ...(v[id]?.preview&&!v[id].unchecked&&!v[id].verificationFailure?{unchecked:'cancelled'}:{}),
      ...(v[id]?.phase==='exporting'&&v[id]?.response?{response:{...v[id].response!,exportUnavailable:'Saved-file preparation was stopped.'}}:{})}}));
  }, []);
  // The Rust engine loads while an Integration tab is open, so the first run does not wait for it (CORE-ALLOC1).
  const hasIntegrationTab = workspaces.workspaceInstances.some(v => v.workspaceKind === 'new-integration');
  useEffect(() => { if (hasIntegrationTab) warmIntegrationEngine(); }, [hasIntegrationTab]);
  const create = useCallback((draft: IntegrationDraft, title = 'New Integration') => current.current.createNewIntegrationTabs([{title, state: {...draft, formulaView: 'compact'}}])[0], []);
  const openDraft = useCallback((source?: string) => {
    if (!enteredRef.current) {
      enteredRef.current = true; setEntered(true);
      const saved = loadIntegrationDrafts(localStorage);
      if (saved.length) {
        current.current.createNewIntegrationTabs(saved.map(v => ({
          title: v.title, state: {...v.draft, formulaView: v.formulaView ?? 'compact'},
        })));
        // First opening from Guide must restore the user's work and still create a separate example.
        if (source === undefined) return;
      }
    }
    create({...readIntegrationDraft(null), source:source ?? ''});
  }, [create]);
  const open = useCallback(() => openDraft(), [openDraft]);
  const change = useCallback((id: string, draft: IntegrationDraft) => {
    jobs.current.get(id)?.abort(); jobs.current.delete(id);
    revisions.current.set(id, (revisions.current.get(id) ?? 0) + 1);
    const previous = current.current.workspaceInstances.find(v => v.id === id);
    current.current.updateInstanceSurfaceState(id, {...draft, formulaView: readFormulaView(previous?.surfaceState)});
    setViews(v => ({...v,[id]:{...v[id],running:false,phase:undefined,notice:undefined,
      ...(v[id]?.preview&&!v[id].unchecked&&!v[id].verificationFailure?{unchecked:'cancelled'}:{}),
      ...(v[id]?.phase==='exporting'&&v[id]?.response?{response:{...v[id].response!,exportUnavailable:'Saved-file preparation was stopped.'}}:{})}}));
  }, []);
  const setFormulaView = useCallback((id: string, formulaView: FormulaView) => {
    const instance = current.current.workspaceInstances.find(v => v.id === id);
    if (instance?.workspaceKind === 'new-integration') current.current.updateInstanceSurfaceState(id, {...readIntegrationDraft(instance.surfaceState), formulaView});
  }, []);
  const run = useCallback(async (id: string, artifact?: string, action?: 'open' | 'verify') => {
    const instance = current.current.workspaceInstances.find(v => v.id === id);
    if (!instance) return;
    const workspace = workspaceInstanceRuntimeContext(instance); if (!workspace) return;
    jobs.current.get(id)?.abort(); const abort = new AbortController(); jobs.current.set(id, abort);
    const revision = (revisions.current.get(id) ?? 0) + 1; revisions.current.set(id, revision);
    const request = readIntegrationDraft(instance.surfaceState);
    let targetId=id, published=false, previewed=false;
    setViews(v => {
      const prior = v[id];
      // Opening a file interrupts any background check of the current formula.
      // Keep its verdict if the file is invalid or opens in another tab.
      const answer = artifact !== undefined
        ? {unchecked: prior?.preview && !prior.verificationFailure ? prior.unchecked ?? 'cancelled' : prior?.unchecked}
        : {preview:undefined, unchecked:undefined, verificationFailure:undefined};
      return {...v, [id]:{...prior, ...answer, running:true, phase:'solving', notice:undefined}};
    });
    const targetCurrent=()=>!abort.signal.aborted&&jobs.current.get(targetId)===abort&&current.current.workspaceInstances.some(v=>v.id===targetId);
    try {
      const result = await runIntegrationJob({request, artifact, action}, workspace, revision, () => revisions.current.get(id) ?? 0,
        () => current.current.workspaceInstances.some(v => v.id === id), abort.signal, undefined, {
          candidate: preview => {if(!abort.signal.aborted&&jobs.current.get(id)===abort){previewed=true;setView(id,{preview,response:undefined,unchecked:undefined,phase:'checking'});}},
          verified: response => {
            if(abort.signal.aborted||jobs.current.get(id)!==abort)return;
            published=true;
            if(action==='open'){targetId=create(response.request,'Saved integral');jobs.current.set(targetId,abort);}
            setView(targetId,{response,preview:undefined,unchecked:undefined,verificationFailure:undefined,phase:undefined,running:true});
          },
          exporting:()=>{if(!abort.signal.aborted&&jobs.current.get(targetId)===abort)setView(targetId,{phase:'exporting',running:true});},
        });
      if (abort.signal.aborted) return;
      if (!result) {
        if (previewed && !published && targetCurrent()) setView(id, {unchecked:'cancelled'});
        return;
      }
      if (artifact && result.document.outcomeKind === 'error') {setView(id, {notice: result.document.error ?? 'Artifact verification failed.'}); return;}
      if(published){if(targetCurrent())setView(targetId,{response:result,phase:undefined});}
      else if (previewed && result.document.outcomeKind === 'error') {
        const reason = result.document.error || result.document.title;
        setView(id, result.document.title === 'Verification failed' && !result.stop
          ? {verificationFailure:reason} : {unchecked:result.stop ?? reason});
      }
      else if (action === 'open') {
        const nextId = create(result.request, 'Saved integral'); setView(nextId, {response: result});
      } else setView(id, {response: result,preview:undefined,unchecked:undefined,phase:undefined});
    } catch (e) {
      if (!abort.signal.aborted && current.current.workspaceInstances.some(v => v.id === id)) {
        const message = e instanceof Error ? e.message : String(e);
        if (artifact) setView(id, {notice: message});
        else if(published&&targetCurrent())setViews(v=>({...v,[targetId]:{...v[targetId],response:{...v[targetId].response!,exportUnavailable:message},phase:undefined}}));
        else if (previewed && !published) setView(id, {unchecked:message || 'Verification interrupted.'});
        else if (!published) setView(id, {preview:undefined,response: {request, document: integrationError(message), elapsedMs: 0, usage: {work: 0, allocation: 0}, checks: []}});
      }
    } finally {
      for(const key of new Set([id,targetId]))if (jobs.current.get(key) === abort) {jobs.current.delete(key);if(current.current.workspaceInstances.some(v=>v.id===key))setView(key, {running: false,phase:undefined});}
    }
  }, [create, setView]);
  useEffect(() => {
    const ids = new Set(workspaces.workspaceInstances.map(v => v.id));
    for (const [id, job] of jobs.current) if (!ids.has(id)) {job.abort(); jobs.current.delete(id); revisions.current.delete(id);}
    setViews(previous => {const removed = Object.keys(previous).filter(id => !ids.has(id)); if (!removed.length) return previous; const next = {...previous}; for (const id of removed) delete next[id]; return next;});
    if (entered) {
      try {saveIntegrationDrafts(localStorage, workspaces.workspaceInstances.filter(v => v.workspaceKind === 'new-integration').map(v => ({title: v.title, draft: readIntegrationDraft(v.surfaceState), formulaView: readFormulaView(v.surfaceState)})));}
      catch (e) {const id = workspaces.activeInstanceId; setView(id, {notice: e instanceof Error ? e.message : 'Draft persistence unavailable.'});}
    }
  }, [entered, workspaces.workspaceInstances, workspaces.activeInstanceId, setView]);
  useEffect(() => {const running = jobs.current; return () => {for (const job of running.values()) job.abort(); running.clear();};}, []);
  return {views, open, openDraft, change, run, stop, setFormulaView};
}
export type NewIntegrationRuntime = ReturnType<typeof useNewIntegrationRuntime>;
