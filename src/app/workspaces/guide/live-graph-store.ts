// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { GraphWorkspaceSessionStateV7 } from '../../graphing/graph-workspace-session';

/** The Guide examples a reader can try in place (GUIDE8). Every other example opens in a new tab. */
export const GUIDE_LIVE_EXAMPLE_IDS = ['parabola'] as const;

export function isGuideLiveExample(exampleId: string) {
  return (GUIDE_LIVE_EXAMPLE_IDS as readonly string[]).includes(exampleId);
}

type Session = GraphWorkspaceSessionStateV7;

/**
 * The reader's practice, in memory only (GUIDE8): never in drafts, History, settings or any tab's storage.
 * Edits stay while the Guide tab is open, across articles and tabs, and are cleared when the Guide tab
 * closes or the page reloads. One example is live at a time; starting another closes the first and keeps
 * its edits. This module holds no Graphing code, so the shell can clear it without loading Graphing.
 */
function createGuideLiveStore() {
  const sessions = new Map<string, Session>();
  let activeId: string | null = null;
  return {
    active: () => activeId,
    /** Opens an example: the reader's earlier edits when there are any, otherwise `fresh()`. */
    start(exampleId: string, fresh: () => Session): Session {
      activeId = exampleId;
      const kept = sessions.get(exampleId);
      if (kept) return kept;
      const session = fresh();
      sessions.set(exampleId, session);
      return session;
    },
    get: (exampleId: string) => sessions.get(exampleId),
    set(exampleId: string, session: Session) { sessions.set(exampleId, session); },
    /** Back to the example as written. */
    reset(exampleId: string, fresh: () => Session): Session {
      const session = fresh();
      sessions.set(exampleId, session);
      return session;
    },
    /** Stops showing it; the edits stay for the next try. */
    close(exampleId: string) { if (activeId === exampleId) activeId = null; },
    clear() { sessions.clear(); activeId = null; },
  };
}

export const guideLiveStore = createGuideLiveStore();
