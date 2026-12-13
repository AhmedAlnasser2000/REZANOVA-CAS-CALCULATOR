// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { memo, useCallback, useLayoutEffect, useMemo, useRef } from 'react';
import type { WorkspaceInstanceRuntimeContext } from '../../types/calculator/workspace-instance-types';
import GraphWorkspacePage from './GraphWorkspacePage';
import type { GraphWorkspaceSessionStateV7 } from './graph-workspace-session';
import { migrateGraphWorkspaceSessionState } from './graph-workspace-session-validation';

type OpenGraphTab = (build: (instanceId: string, title: string) => GraphWorkspaceSessionStateV7) => void;

function sameContext(left: WorkspaceInstanceRuntimeContext, right: WorkspaceInstanceRuntimeContext) {
  return left.workspaceInstanceId === right.workspaceInstanceId
    && left.workspaceInstanceLabel === right.workspaceInstanceLabel
    && left.workspaceInstanceRevision === right.workspaceInstanceRevision
    && left.workspaceKind === right.workspaceKind
    && left.compartmentId === right.compartmentId
    && left.compartmentLabel === right.compartmentLabel;
}

// The shell renders again whenever any job starts or ends, which a moving slider causes on every display
// frame. The page renders again only when something it is given has changed.
const GraphWorkspacePageWhenChanged = memo(GraphWorkspacePage, (before, after) => (
  before.session === after.session
  && before.gpuRendering === after.gpuRendering
  && before.onUpdateSession === after.onUpdateSession
  && before.onOpenGraphTab === after.onOpenGraphTab
  && sameContext(before.workspaceContext, after.workspaceContext)
));

export default function GraphWorkspacePageHost({
  gpuRendering,
  onOpenGraphTab,
  onUpdateSession,
  session: rawSession,
  workspaceContext,
}: {
  gpuRendering: 'auto' | 'off';
  onOpenGraphTab?: OpenGraphTab;
  onUpdateSession: (session: GraphWorkspaceSessionStateV7) => void;
  session: unknown;
  workspaceContext: WorkspaceInstanceRuntimeContext;
}) {
  // Checking the stored session reads all of it: once per stored session, not once per render.
  const session = useMemo(() => migrateGraphWorkspaceSessionState(rawSession), [rawSession]);
  // The shell passes new function objects on every render; the page gets ones that stay the same and call the newest.
  const updateRef = useRef(onUpdateSession);
  const openRef = useRef(onOpenGraphTab);
  useLayoutEffect(() => { updateRef.current = onUpdateSession; openRef.current = onOpenGraphTab; });
  const updateSession = useCallback((next: GraphWorkspaceSessionStateV7) => updateRef.current(next), []);
  const openGraphTab = useCallback<OpenGraphTab>((build) => openRef.current?.(build), []);
  if (!session) {
    return (
      <div className="graph-page-load-failure" role="alert">
        Graphing could not validate this workspace session.
      </div>
    );
  }
  return (
    <GraphWorkspacePageWhenChanged
      gpuRendering={gpuRendering}
      {...(onOpenGraphTab ? { onOpenGraphTab: openGraphTab } : {})}
      onUpdateSession={updateSession}
      session={session}
      workspaceContext={workspaceContext}
    />
  );
}
