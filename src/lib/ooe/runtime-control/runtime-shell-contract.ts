// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

export type OoeRuntimeShellLifecycle =
  | 'running'
  | 'completed'
  | 'cancelled'
  | 'failed'
  | 'fallback'
  | 'stale';

export type OoeRuntimeShellHostExecution = {
  kind?: string;
  hostId?: string;
  isolated?: boolean;
  terminalStatus?: string;
  fallbackFromHostId?: string;
  reason?: string;
  fallbackReason?: string;
  termination?: string;
};

export type OoeRuntimeShellLaunchTicketEvidence = {
  id: string;
  historyLaunchOrder: number;
  workspaceInstanceId?: string;
  workspaceInstanceLabel?: string;
};

export type OoeRuntimeShellEvidence = {
  contractVersion: 1;
  shellId: string;
  capabilityId: string;
  primaryHostId: string;
  selectedHostId: string;
  fallbackHostId?: string;
  lifecycle: OoeRuntimeShellLifecycle;
  isolated: boolean;
  hostStatus?: string;
  fallbackFromHostId?: string;
  fallbackReason?: string;
  termination?: string;
  launchTicket?: OoeRuntimeShellLaunchTicketEvidence;
};

type BuildRuntimeShellEvidenceInput = {
  shellId: string;
  capabilityId: string;
  primaryHostId: string;
  fallbackHostId?: string;
  lifecycle?: OoeRuntimeShellLifecycle;
  hostExecution?: OoeRuntimeShellHostExecution;
  launchTicket?: OoeRuntimeShellLaunchTicketEvidence;
};

function lifecycleFromHostExecution(
  hostExecution: OoeRuntimeShellHostExecution | undefined,
  fallbackLifecycle: OoeRuntimeShellLifecycle,
): OoeRuntimeShellLifecycle {
  if (!hostExecution) {
    return fallbackLifecycle;
  }

  if (hostExecution.kind === 'fallback') {
    return 'fallback';
  }

  switch (hostExecution.terminalStatus) {
    case 'cancelled':
      return 'cancelled';
    case 'failed':
      return 'failed';
    case 'fallback':
      return 'fallback';
    case 'completed':
      return 'completed';
    default:
      return fallbackLifecycle;
  }
}

export function buildOoeRuntimeShellEvidence({
  shellId,
  capabilityId,
  primaryHostId,
  fallbackHostId,
  lifecycle = 'completed',
  hostExecution,
  launchTicket,
}: BuildRuntimeShellEvidenceInput): OoeRuntimeShellEvidence {
  return {
    contractVersion: 1,
    shellId,
    capabilityId,
    primaryHostId,
    selectedHostId: hostExecution?.hostId ?? primaryHostId,
    fallbackHostId,
    lifecycle: lifecycleFromHostExecution(hostExecution, lifecycle),
    isolated: Boolean(hostExecution?.isolated),
    hostStatus: hostExecution?.kind,
    fallbackFromHostId: hostExecution?.fallbackFromHostId,
    fallbackReason: hostExecution?.reason ?? hostExecution?.fallbackReason,
    termination: hostExecution?.termination,
    launchTicket,
  };
}
