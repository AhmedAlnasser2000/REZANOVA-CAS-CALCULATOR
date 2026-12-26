// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { useSyncExternalStore } from 'react';
import { getDesktopUpdateState, subscribeDesktopUpdates, type DesktopUpdateState } from './desktop-updates';

/** What the desktop app's update bar and Settings show. */
export function useDesktopUpdates(): DesktopUpdateState {
  return useSyncExternalStore(subscribeDesktopUpdates, getDesktopUpdateState, getDesktopUpdateState);
}
