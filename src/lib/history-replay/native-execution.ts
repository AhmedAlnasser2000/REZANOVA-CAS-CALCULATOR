import { runCalculusCanonicalRuntimeRequest, type RunCalculusModeRequest } from '../modes/calculus';
import type { HistoryReplayExecution, HistoryReplayWorkspace } from './fixture-contract';

/**
 * Replays a stored History request natively. Only old Calculus's fixtures remain (G1 STRIP1 removed the other locked
 * workspaces and their fixtures); they leave with Calculus in OLD-CODE-REMOVAL.
 */
export async function executeHistoryReplayRequest(
  workspace: HistoryReplayWorkspace,
  request: Record<string, unknown>,
): Promise<HistoryReplayExecution> {
  switch (workspace) {
    case 'calculus':
      return { outcome: await runCalculusCanonicalRuntimeRequest(request as RunCalculusModeRequest) };
  }
}
