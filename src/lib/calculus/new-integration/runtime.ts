// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { WorkspaceInstanceRuntimeContext } from '../../../types/calculator';
import { runOoeRuntimeJob } from '../../ooe/runtime-control/runtime-coordinator';
import { buildOoeInputRevisionId } from '../../ooe/job-launch/job-contract';
import { subscribeToOoeActiveJobChanges, requestOoeJobCancellation } from '../../ooe/job-launch/active-job-registry';
import { buildOoeRuntimeShellEvidence } from '../../ooe/runtime-control/runtime-shell-contract';
import { validateCanonicalResultDocument } from '../../result-contract/current';
import { integrationError } from './error';
import { boundedSource, validIntegrationLimits, validIntegrationPreview, validIntegrationObservation, MAX_INTEGRATION_ARTIFACT_BYTES,
  type IntegrationJob, type IntegrationResponse, type IntegrationJobCallbacks } from './types';
import { engineRequest, enginePreview, engineResponse, type IntegrationEngine } from './engine';
import { appIntegrationEngine } from './engine-pool';
export const INTEGRATION_HOST = 'new-integration-worker-runtime';
export type { IntegrationEngine } from './engine';
export const INTEGRATION_CAPABILITY = 'calculus.new-integration';
export const integrationDefinition = {planId: `plan.${INTEGRATION_CAPABILITY}`, capabilityId: INTEGRATION_CAPABILITY, hostId: INTEGRATION_HOST,
  nodeId: `node.${INTEGRATION_CAPABILITY}`, phaseId: INTEGRATION_CAPABILITY};
export const integrationRevision = (instanceId: string, revision: number) => buildOoeInputRevisionId(INTEGRATION_CAPABILITY, {instanceId, revision});
/** One isolated engine run (W0C-1's shared loader, Integration PORT4 G1), one Integration-owned OOE job. The saved
 * file arrives with the checked answer: Rust writes it with the proof. */
export async function runIntegrationJob(suppliedJob: IntegrationJob, workspace: WorkspaceInstanceRuntimeContext, revision: number,
  currentRevision: () => number, isOpen: () => boolean, signal: AbortSignal, engine: IntegrationEngine = appIntegrationEngine,
  callbacks: IntegrationJobCallbacks = {}): Promise<IntegrationResponse | null> {
  const job: IntegrationJob = {...suppliedJob, request: {...suppliedJob.request, limits: {...suppliedJob.request.limits}}};
  let cancelled = false;
  const current = () => !signal.aborted && isOpen() && revision === currentRevision();
  const metadata = ({status, jobContext, controlTraceEvents}: Parameters<NonNullable<Parameters<typeof runOoeRuntimeJob>[0]['buildMetadata']>>[0]) => ({
    ...integrationDefinition, status, ...jobContext, traceEvents: [...controlTraceEvents],
    runtimeShell: buildOoeRuntimeShellEvidence({shellId: 'new-integration-shell', capabilityId: INTEGRATION_CAPABILITY, primaryHostId: INTEGRATION_HOST,
      hostExecution: {kind: 'worker', hostId: INTEGRATION_HOST, isolated: true, terminalStatus: cancelled ? 'cancelled' : 'completed'}}),
  });
  const options = {workspaceInstance: workspace, activeInputRevisionId: () => integrationRevision(workspace.workspaceInstanceId, currentRevision()),
    isWorkspaceInstanceOpen: () => isOpen(), commitPolicy: 'commitLatestOnly' as const};
  const failure = (message: string): IntegrationResponse => ({document: integrationError(message), request: job.request,
    elapsedMs: 0, usage: {work: 0, allocation: 0}, checks: []});
  function exchange(registryId: string, shouldCancel: () => boolean): Promise<IntegrationResponse> {
    return new Promise((resolve, reject) => {
      let settled = false, unsubscribe = () => {}, previewed = false;
      const run = new AbortController(), started = performance.now();
      const finish = (result?: IntegrationResponse, error?: Error) => {
        if (settled) return; settled = true; unsubscribe(); signal.removeEventListener('abort', stop);
        if (error) {run.abort(); reject(error);} else resolve(result!);
      };
      const stop = () => {
        if (settled) return; cancelled = true; run.abort();
        finish(undefined, new DOMException('Integration stopped', 'AbortError'));
        requestOoeJobCancellation(registryId, {requestedBy: 'user', reason: 'New Integration stopped.'});
      };
      if (signal.aborted || shouldCancel()) {stop(); return;}
      signal.addEventListener('abort', stop, {once: true});
      unsubscribe = subscribeToOoeActiveJobChanges(() => {if (shouldCancel()) stop();});
      try {
        if (!boundedSource(job.request.source) || !validIntegrationLimits(job.request.limits)) throw new Error('Invalid request or source exceeds 64 KiB.');
        if (job.artifact !== undefined && (job.artifact.length > MAX_INTEGRATION_ARTIFACT_BYTES || new TextEncoder().encode(job.artifact).length > MAX_INTEGRATION_ARTIFACT_BYTES)) throw new Error('Artifact exceeds 16 MiB.');
        const input = engineRequest(job);
        // The page's own parse failed (as the TypeScript lowering's did): its message, before any engine run.
        if (typeof input !== 'string') {finish({...failure(input.parseError), failedStage: 'solve'}); return;}
        const onPreview = (text: string) => {
          if (settled || signal.aborted || shouldCancel()) return;
          try {
            if (previewed || job.artifact !== undefined) throw new Error('Invalid integration candidate.');
            const preview = enginePreview(text, job.request, performance.now() - started);
            if (preview === undefined) return;
            if (!validIntegrationPreview(preview, job.request)) throw new Error('Invalid integration candidate.');
            previewed = true; if (current()) callbacks.candidate?.(preview);
          } catch (error) {finish(undefined, error instanceof Error ? error : new Error('Invalid integration candidate.'));}
        };
        engine(input, run.signal, onPreview).then(outcome => {
          if (settled) return;
          if (signal.aborted || shouldCancel()) {stop(); return;}
          const response = engineResponse(outcome, job, performance.now() - started);
          if (response === 'stopped') {stop(); return;}
          const validation = validateCanonicalResultDocument(response.document);
          if (!validation.ok) throw new Error(validation.failure.message);
          if (!validIntegrationObservation(response)
            || !Array.isArray(response.checks) || response.checks.length > 100_000 || response.checks.some(s => typeof s !== 'string' || !boundedSource(s))
            || (response.artifact !== undefined && (typeof response.artifact !== 'string' || response.artifact.length > MAX_INTEGRATION_ARTIFACT_BYTES
              || new TextEncoder().encode(response.artifact).length > MAX_INTEGRATION_ARTIFACT_BYTES))) throw new Error('Invalid integration observations.');
          if (validation.validated.value.primary && !['rational-antiderivative', 'exponential-antiderivative', 'non-elementary'].includes(validation.validated.value.primary.kind)) throw new Error('Unsupported Integration answer kind.');
          if (!response.request || !boundedSource(response.request.source) || !validIntegrationLimits(response.request.limits)
            || (job.action !== 'open' && response.request.source !== job.request.source)
            || JSON.stringify(response.request.limits) !== JSON.stringify(job.request.limits)) throw new Error('Invalid integration response request.');
          if ((response.artifact !== undefined) !== (validation.validated.value.outcomeKind !== 'error')) throw new Error('Invalid integration checked outcome.');
          finish({...response, document: validation.validated.value});
        }).catch(error => finish(undefined, error instanceof Error ? error : new Error('Invalid integration engine response.')));
      } catch (error) {
        finish(failure(error instanceof Error ? error.message : String(error)));
      }
    });
  }
  const checked = await runOoeRuntimeJob({definition: integrationDefinition, routeLabel: 'New Integration',
    routeSnapshot: {instanceId: workspace.workspaceInstanceId, revision}, options,
    run: context => exchange(context.registryId, context.shouldCancel), buildMetadata: metadata});
  if (checked.ooe.commitAssessment.legality !== 'commitAllowed' || !current()) return null;
  const response = checked.payload;
  if (response.document.outcomeKind !== 'error') callbacks.verified?.(response);
  return response;
}
