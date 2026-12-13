// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { WorkspaceInstanceRuntimeContext } from '../../types/calculator';
import { runOoeRuntimeJob } from '../ooe/runtime-control/runtime-coordinator';
import { buildOoeInputRevisionId } from '../ooe/job-launch/job-contract';
import { subscribeToOoeActiveJobChanges, requestOoeJobCancellation } from '../ooe/job-launch/active-job-registry';
import { buildOoeRuntimeShellEvidence } from '../ooe/runtime-control/runtime-shell-contract';
import { validateCanonicalResultDocument } from '../result-contract/current';
import { enginePreview, engineResponse, equationFailure, type EquationEngine } from './engine';
import { appEquationEngine } from './engine-pool';
import { validEquationRequest, type EquationPreview, type EquationRequest, type EquationResponse } from './types';

export { equationFailure } from './engine';
export type { EquationEngine } from './engine';
export const EQUATION_HOST = 'new-equation-worker-runtime';
export const EQUATION_CAPABILITY = 'equation.new-equation';
export const equationDefinition = {
  planId: `plan.${EQUATION_CAPABILITY}`, capabilityId: EQUATION_CAPABILITY, hostId: EQUATION_HOST,
  nodeId: `node.${EQUATION_CAPABILITY}`, phaseId: EQUATION_CAPABILITY,
};
export const equationRevision = (instanceId: string, revision: number) => buildOoeInputRevisionId(EQUATION_CAPABILITY, { instanceId, revision });

const STYLES = ['exact', 'decimal', 'both'] as const;
/** A preview from the engine: presentation rows in every style and one note per row. */
function validPreview(v: unknown, request: EquationRequest): v is EquationPreview {
  if (!v || typeof v !== 'object') return false;
  const p = v as Partial<EquationPreview>;
  return Array.isArray(p.rowNotes) && p.rowNotes.length === request.rows.length && typeof p.assumptionsComplete === 'boolean'
    && !!p.presentations && STYLES.every(s => { const x = p.presentations?.[s]; return !!x && Array.isArray(x.rows) && typeof x.copyLatex === 'string' && typeof x.plainText === 'string'; });
}

/**
 * Run one New Equation request on the Rust engine (W0C-2 PARITY1: `req_solve` through W0C-1's shared loader, a fresh
 * worker each run). Stop terminates the worker; an edit (a newer revision), a closed tab or an abort drops the
 * response. There is no main-thread fallback. `onPreview` receives the decided answer before verification (not checked
 * yet), only while the run is still current.
 */
export async function runEquationJob(suppliedRequest: EquationRequest, workspace: WorkspaceInstanceRuntimeContext, revision: number,
  currentRevision: () => number, isOpen: () => boolean, signal: AbortSignal, engine: EquationEngine = appEquationEngine,
  onPreview?: (preview: EquationPreview) => void) {
  const request: EquationRequest = { ...suppliedRequest, rows: [...suppliedRequest.rows], targets: [...suppliedRequest.targets], limits: { ...suppliedRequest.limits } };
  let cancelled = false;
  const envelope = await runOoeRuntimeJob({
    definition: equationDefinition, routeLabel: 'New Equation', routeSnapshot: { instanceId: workspace.workspaceInstanceId, revision },
    options: { workspaceInstance: workspace, activeInputRevisionId: () => equationRevision(workspace.workspaceInstanceId, currentRevision()),
      isWorkspaceInstanceOpen: () => isOpen(), commitPolicy: 'commitLatestOnly' },
    run: context => new Promise<EquationResponse>((resolve, reject) => {
      let unsubscribe = () => {};
      let settled = false;
      const run = new AbortController(), started = performance.now();
      const finish = (result?: EquationResponse, error?: Error) => {
        if (settled) return;
        settled = true; unsubscribe(); signal.removeEventListener('abort', stop);
        if (error) { run.abort(); reject(error); } else resolve(result as EquationResponse);
      };
      const stop = () => {
        if (settled) return;
        cancelled = true;
        run.abort();
        finish(undefined, new DOMException('Equation stopped', 'AbortError'));
        requestOoeJobCancellation(context.registryId, { requestedBy: 'user', reason: 'New Equation stopped.' });
      };
      if (signal.aborted || context.shouldCancel()) { stop(); return; }
      signal.addEventListener('abort', stop, { once: true });
      unsubscribe = subscribeToOoeActiveJobChanges(() => { if (context.shouldCancel()) stop(); });
      try {
        if (!validEquationRequest(request)) throw new Error('Invalid request or rows exceed 64 KiB.');
        const preview = (text: string) => {
          if (settled || signal.aborted || context.shouldCancel()) return;
          try {
            const p = enginePreview(text);
            if (!validPreview(p, request)) throw new Error('Invalid equation engine response.');
            if (isOpen() && revision === currentRevision()) onPreview?.(p);
          } catch {
            finish(undefined, new Error('Invalid equation engine response.'));
          }
        };
        engine(JSON.stringify(request), run.signal, preview).then(outcome => {
          if (settled) return;
          if (signal.aborted || context.shouldCancel()) { stop(); return; }
          const response = engineResponse(outcome, request, performance.now() - started);
          if (response === 'stopped') { stop(); return; }
          const checked = validateCanonicalResultDocument(response.document);
          if (!checked.ok) finish(undefined, new Error(checked.failure.message));
          else if (checked.validated.value.primary && checked.validated.value.primary.kind !== 'equation-outcome') finish(undefined, new Error('Unsupported Equation answer kind.'));
          else finish({ ...response, document: checked.validated.value });
        }).catch(() => finish(undefined, new Error('Invalid equation engine response.')));
      } catch (e) {
        finish(equationFailure(request, e instanceof Error ? e.message : String(e)));
      }
    }),
    buildMetadata: ({ status, jobContext, controlTraceEvents }) => ({ ...equationDefinition, status, ...jobContext, traceEvents: [...controlTraceEvents],
      runtimeShell: buildOoeRuntimeShellEvidence({ shellId: 'new-equation-shell', capabilityId: EQUATION_CAPABILITY, primaryHostId: EQUATION_HOST,
        hostExecution: { kind: 'worker', hostId: EQUATION_HOST, isolated: true, terminalStatus: cancelled ? 'cancelled' : 'completed' } }) }),
  });
  return envelope.ooe.commitAssessment.legality === 'commitAllowed' && !signal.aborted && isOpen() && revision === currentRevision() ? envelope.payload : null;
}
