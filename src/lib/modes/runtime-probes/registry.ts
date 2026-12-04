import type {
  ResultProducerDraft,
  LauncherLeafId,
} from '../../../types/calculator';
import type { OoeJobContextOptions } from '../../ooe/job-launch/job-contract';
import type { OoeRuntimeMetadata } from '../../ooe/runtime-control/runtime-envelope';
import type { OoeRuntimeShellEvidence } from '../../ooe/runtime-control/runtime-shell-contract';
import { INTEGRATION_CAPABILITY, INTEGRATION_HOST, runIntegrationJob } from '../../calculus/new-integration/runtime';
import { DEFAULT_INTEGRATION_LIMITS } from '../../calculus/new-integration/types';
import { EQUATION_CAPABILITY, EQUATION_HOST, runEquationJob } from '../../new-equation/runtime';
import { DEFAULT_EQUATION_LIMITS, type EquationRequest } from '../../new-equation/types';
import {
  buildCalculusOoeSnapshot,
  runCalculusModeWithOoePilot,
  type RunCalculusModeRequest,
} from '../calculus';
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
const newEquationRequest: EquationRequest = { rows: ['x^2=1'], targets: ['x'], domain: 'real', limits: DEFAULT_EQUATION_LIMITS, digits: 6 };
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

export type RuntimeProbeExecution = {
  payload: unknown;
  ooe: OoeRuntimeMetadata & {
    runtimeShell?: OoeRuntimeShellEvidence;
  };
};

export type WorkspaceRuntimeProbe = {
  workspace: RuntimeProbeWorkspaceId;
  capabilityId: string;
  primaryHostId: string;
  fallbackHostId: string;
  shellId: string;
  request: object;
  requestSnapshot: object;
  execute: (options?: OoeJobContextOptions) => Promise<RuntimeProbeExecution>;
  outcome: (payload: unknown) => ResultProducerDraft;
};

function directOutcome(payload: unknown) {
  return payload as ResultProducerDraft;
}

const calculusRequest: RunCalculusModeRequest = {
  screen: 'finiteLimit',
  indefiniteIntegral: { bodyLatex: '' },
  definiteIntegral: { bodyLatex: '', lower: '0', upper: '1' },
  improperIntegral: {
    bodyLatex: '',
    lowerKind: 'finite',
    lower: '1',
    upperKind: 'posInfinity',
    upper: '',
  },
  finiteLimit: { bodyLatex: 'x^2', target: '2', direction: 'two-sided' },
  infiniteLimit: { bodyLatex: '', targetKind: 'posInfinity' },
  limit: { requestLatex: '' },
  maclaurin: { bodyLatex: '', kind: 'maclaurin', center: '0', order: 3 },
  taylor: { bodyLatex: '', kind: 'taylor', center: '0', order: 3 },
  laplace: { bodyLatex: '' },
  partialDerivative: { bodyLatex: '', variable: 'x' },
  firstOrderOde: { lhsLatex: '', rhsLatex: '', classification: 'separable' },
  secondOrderOde: { a2: '1', a1: '0', a0: '1', forcingLatex: '0' },
  numericIvp: { bodyLatex: '', x0: '0', y0: '1', xEnd: '1', step: '0.1', method: 'rk4' },
};

export const WORKSPACE_RUNTIME_PROBES = [
  {
    workspace: 'calculus',
    capabilityId: 'calculus.evaluate',
    primaryHostId: 'calculus-worker-runtime',
    fallbackHostId: 'calculus-runtime',
    shellId: 'calculus-worker-shell',
    request: calculusRequest,
    requestSnapshot: buildCalculusOoeSnapshot(calculusRequest),
    execute: (options) => runCalculusModeWithOoePilot(calculusRequest, options),
    outcome: directOutcome,
  },
] as const satisfies readonly WorkspaceRuntimeProbe[];
