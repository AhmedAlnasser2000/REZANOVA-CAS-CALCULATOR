// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { useSyncExternalStore } from 'react';
import { getOfflineAppState, subscribeOfflineApp, type OfflineAppState } from './offline-app';

/** The offline app's state for the shell: install action, installed, update ready, ready offline. */
export function useOfflineApp(): OfflineAppState {
  return useSyncExternalStore(subscribeOfflineApp, getOfflineAppState, getOfflineAppState);
}
