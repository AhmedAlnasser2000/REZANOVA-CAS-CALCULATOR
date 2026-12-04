import { useEffect, useState } from 'react';
import {
  formatPendingRuntimeStatusLabel,
  formatReadyRuntimeElapsedLabel,
  runtimeElapsedMs,
} from './runtimeElapsedTime';
import type { PendingRuntimeStatus } from './useHistoryDisplayRuntime';

/**
 * The OOE tickets the calculator shell shows as running. Old Calculus is the only shell workspace left that launches
 * one; G1 STRIP1 (2026-12-04) removed the others' capabilities with their workspaces.
 */
export const USER_VISIBLE_OOE_TICKET_CAPABILITY_IDS = [
  'calculus.evaluate',
] as const;

export function useDisplayRuntimeStatus({
  activeRuntimeStatus,
  editorAnalysisStopped,
  lastRuntimeElapsedMs,
}: {
  activeRuntimeStatus: PendingRuntimeStatus | null;
  editorAnalysisStopped: boolean;
  lastRuntimeElapsedMs: number | null;
}) {
  const activeRuntimeStartedAtMs = activeRuntimeStatus?.startedAtMs ?? null;
  const activeRuntimeStatusKind = activeRuntimeStatus?.status ?? null;
  const activeRuntimeTicketId = activeRuntimeStatus?.ticketId ?? null;
  const [runtimeElapsedNowMs, setRuntimeElapsedNowMs] = useState(() => Date.now());

  useEffect(() => {
    if (activeRuntimeStartedAtMs === null || activeRuntimeStatusKind === null) {
      return undefined;
    }

    const intervalId = window.setInterval(() => {
      setRuntimeElapsedNowMs(Date.now());
    }, 250);

    return () => window.clearInterval(intervalId);
  }, [
    activeRuntimeStartedAtMs,
    activeRuntimeStatusKind,
    activeRuntimeTicketId,
  ]);

  const activeRuntimeStatusLabel = activeRuntimeStatus
    ? formatPendingRuntimeStatusLabel(
        activeRuntimeStatus.status,
        runtimeElapsedMs(activeRuntimeStatus.startedAtMs, runtimeElapsedNowMs),
      )
    : null;
  const readyRuntimeStatusLabel = lastRuntimeElapsedMs !== null
    ? formatReadyRuntimeElapsedLabel(lastRuntimeElapsedMs)
    : 'Ready';
  const editorRuntimeStopDisabled =
    activeRuntimeStatusKind === 'stopping'
      ? true
      : editorAnalysisStopped && activeRuntimeStatusKind !== 'computing';

  return {
    activeRuntimeStatusLabel,
    editorRuntimeStopDisabled,
    readyRuntimeStatusLabel,
  };
}
