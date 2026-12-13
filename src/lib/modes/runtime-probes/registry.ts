// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { LauncherLeafId } from '../../../types/calculator';
import { INTEGRATION_CAPABILITY, INTEGRATION_HOST, runIntegrationJob } from '../../calculus/new-integration/runtime';
import { DEFAULT_INTEGRATION_LIMITS } from '../../calculus/new-integration/types';
import { EQUATION_CAPABILITY, EQUATION_HOST, runEquationJob } from '../../new-equation/runtime';
import { DEFAULT_EQUATION_LIMITS, type EquationRequest } from '../../new-equation/types';

export type RuntimeProbeWorkspaceId = Exclude<LauncherLeafId, 'labs' | RetiredRuntimeProbeWorkspaceId>;

/**
 * Launcher leaves whose workspace code was removed in G1 STRIP1 (2026-12-04): they stay listed, greyed, but have no
 * runtime to probe.
 */
export const RETIRED_RUNTIME_PROBE_WORKSPACES = [
  'calculate', 'trigonometry', 'geometry', 'statistics', 'matrix', 'vector', 'table',
] as const;
export type RetiredRuntimeProbeWorkspaceId = typeof RETIRED_RUNTIME_PROBE_WORKSPACES[number];

// Worker-required workspaces have no fallback host or History launch ticket.
// Their successful worker path is covered by the workspace tests and browser probes.
const integrationRequest = { request: { source: '\\int x\\,dx', limits: DEFAULT_INTEGRATION_LIMITS } };
const newEquationRequest: EquationRequest = {
  rows: [{ kind: 'relation', json: ['Equal', ['Power', 'x', { num: '2' }], { num: '1' }], symbols: ['x'], signs: ['eq'], source: 0 }],
  input: [{ math: 'x^2=1' }], targets: ['x'], domain: 'real', limits: DEFAULT_EQUATION_LIMITS, digits: 6,
};
export const WORKER_REQUIRED_RUNTIME_PROBES = [{
  workspace: 'new-integration',
  capabilityId: INTEGRATION_CAPABILITY,
  primaryHostId: INTEGRATION_HOST,
  request: integrationRequest,
  requestSnapshot: {instanceId: 'runtime-probe-new-integration', revision: 3},
  executeUnavailable: (stale: boolean) => runIntegrationJob(integrationRequest, {
    workspaceInstanceId: 'runtime-probe-new-integration',
    workspaceInstanceLabel: 'New Integration probe',
    workspaceInstanceRevision: 3,
    compartmentId: 'calculus',
  }, 3, () => stale ? 4 : 3, () => true, new AbortController().signal,
  () => { throw new Error('Worker execution is unavailable.'); }),
}, {
  workspace: 'new-equation',
  capabilityId: EQUATION_CAPABILITY,
  primaryHostId: EQUATION_HOST,
  request: newEquationRequest,
  requestSnapshot: {instanceId: 'runtime-probe-new-equation', revision: 3},
  executeUnavailable: (stale: boolean) => runEquationJob(newEquationRequest, {
    workspaceInstanceId: 'runtime-probe-new-equation',
    workspaceInstanceLabel: 'New Equation probe',
    workspaceInstanceRevision: 3,
    compartmentId: 'equation',
  }, 3, () => stale ? 4 : 3, () => true, new AbortController().signal,
  () => { throw new Error('Worker execution is unavailable.'); }),
}] as const;
