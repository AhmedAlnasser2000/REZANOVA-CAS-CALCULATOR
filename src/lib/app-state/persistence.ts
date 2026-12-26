// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

type PersistenceModule = typeof import('./tauri');
export { isNativeUiScaleHost, nextUiScale, UI_SCALE_STEPS, type UiScale } from './ui-scale';
export { acknowledgeResultCleanupNotice, HISTORY_CANONICAL_CLEANUP_NOTICE } from './result-cleanup-notice';
export { HISTORY_RETIREMENT_WIPE_NOTICE } from './history-retirement-wipe';


async function loadPersistence() {
  return import('./tauri');
}

export async function bootApp(...args: Parameters<PersistenceModule['bootApp']>) {
  return (await loadPersistence()).bootApp(...args);
}

export async function persistSettings(...args: Parameters<PersistenceModule['persistSettings']>) {
  return (await loadPersistence()).persistSettings(...args);
}

export async function settingsOfOtherWindows(...args: Parameters<PersistenceModule['settingsOfOtherWindows']>) {
  return (await loadPersistence()).settingsOfOtherWindows(...args);
}

export async function loadHistoryEntriesWithCleanup(
  ...args: Parameters<PersistenceModule['loadHistoryEntriesWithCleanup']>
) {
  return (await loadPersistence()).loadHistoryEntriesWithCleanup(...args);
}

export async function appendHistoryEntry(
  ...args: Parameters<PersistenceModule['appendHistoryEntry']>
) {
  return (await loadPersistence()).appendHistoryEntry(...args);
}

export async function clearHistoryEntries(
  ...args: Parameters<PersistenceModule['clearHistoryEntries']>
) {
  return (await loadPersistence()).clearHistoryEntries(...args);
}

export async function deleteHistoryEntry(
  ...args: Parameters<PersistenceModule['deleteHistoryEntry']>
) {
  return (await loadPersistence()).deleteHistoryEntry(...args);
}

export async function loadCalculatorMemorySnapshotWithCleanup(
  ...args: Parameters<PersistenceModule['loadCalculatorMemorySnapshotWithCleanup']>
) {
  return (await loadPersistence()).loadCalculatorMemorySnapshotWithCleanup(...args);
}

export async function persistCalculatorMemorySnapshot(
  ...args: Parameters<PersistenceModule['persistCalculatorMemorySnapshot']>
) {
  return (await loadPersistence()).persistCalculatorMemorySnapshot(...args);
}

export async function clearCalculatorMemorySnapshot(
  ...args: Parameters<PersistenceModule['clearCalculatorMemorySnapshot']>
) {
  return (await loadPersistence()).clearCalculatorMemorySnapshot(...args);
}
