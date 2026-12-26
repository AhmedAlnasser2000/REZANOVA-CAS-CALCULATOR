// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { useEffect } from 'react';
import { currentTabSession } from './tab-session-window';
import type { WorkspaceInstancesState } from './workspace-instances';

/** Keeps the open tabs for the next start. `remember` is null until the settings are loaded. */
export function useTabSession(state: WorkspaceInstancesState, remember: boolean | null, onRoom: (fits: boolean) => void) {
  useEffect(() => { currentTabSession().markRunning(); }, []);
  useEffect(() => { currentTabSession().onRoom(onRoom); }, [onRoom]);
  useEffect(() => { currentTabSession().keep(state); }, [state]);
  useEffect(() => { currentTabSession().remember(remember); }, [remember]);
}
