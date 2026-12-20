// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { GuideExample } from '../../../types/calculator';
import { graphSessionWithExample } from '../../graphing/graph-examples';
import { createGraphWorkspaceSessionState, type GraphWorkspaceSessionStateV7 } from '../../graphing/graph-workspace-session';

type GraphTarget = Extract<GuideExample['target'], { kind: 'graph' }>;

/** A Graph session holding a Guide example's rows and view, with item ids under `instanceId`. */
export function guideExampleGraphSession(example: GuideExample, instanceId: string, title: string): GraphWorkspaceSessionStateV7 {
  const target = example.target as GraphTarget;
  let next = 0;
  return graphSessionWithExample(createGraphWorkspaceSessionState(instanceId, title), {
    id: example.id, title: example.title, description: example.explanation, category: 'curves',
    latex: target.rows, view: target.view, dimension: target.dimension, viewport: target.viewport,
  }, 'replace', () => `${instanceId}.item.${next += 1}`);
}

/** The session of an example tried in place: its own instance, `guide.live.<example id>`, never saved. */
export function guideLiveGraphSession(example: GuideExample): GraphWorkspaceSessionStateV7 {
  return guideExampleGraphSession(example, `guide.live.${example.id}`, example.title);
}

/**
 * Open in New Tab from a live example: the reader's current rows, slider values and view in a fresh Graph
 * session with the tab's own ids. The tab gets a copy, so nothing it does reaches the Guide's session.
 */
export function liveSessionForTab(session: GraphWorkspaceSessionStateV7, instanceId: string, title: string): GraphWorkspaceSessionStateV7 {
  const tab = createGraphWorkspaceSessionState(instanceId, title);
  const items = structuredClone(session.document.items).map((item, index) => ({ ...item, itemId: `${instanceId}.item.${index + 1}` }));
  return {
    ...tab,
    document: { ...tab.document, contentRevision: 1, mathematicsRevision: 1, items },
    surface: {
      ...tab.surface,
      viewport: { ...session.surface.viewport },
      viewportRevision: 1,
      parameterRevision: 1,
      viewPolicy: structuredClone(session.surface.viewPolicy),
      panes: { ...tab.surface.panes, real: { ...tab.surface.panes.real, dimension: session.surface.panes.real.dimension } },
    },
  };
}
