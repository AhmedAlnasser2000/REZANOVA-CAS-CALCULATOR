// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { invoke } from '@tauri-apps/api/core';
import {
  DEFAULT_SETTINGS,
  type AppBootstrap,
  type CalculatorMemorySnapshot,
  type HistoryEntry,
  type Settings,
  type SettingsPatch,
} from '../../types/calculator';
import { validateCanonicalResultDocument } from '../result-contract/current';
import { rememberResultCleanup } from './result-cleanup-notice';
import { historyRetirementWipeOwed, markHistoryRetirementWipeDone } from './history-retirement-wipe';
import {
  appBootstrapSchema,
  calculatorMemorySnapshotSchema,
  hasValidHistoryResultDocument,
  historyEntrySchema,
  modeIdSchema,
  settingsSchema,
} from './schemas';

export const WEB_PREVIEW_APP_STATE_STORAGE_KEY = 'rezanova-cas:app-state:v1';
/** The key before the app was renamed REZANOVA CAS (RENAME-CAS1, 2026-12-03). Its data is read until the next save
 * moves it to the new key; the old copy is removed only after that save succeeds, so nothing is lost. */
export const LEGACY_WEB_PREVIEW_APP_STATE_STORAGE_KEY = 'rezanova-classwiz-calculator:app-state:v1';
export const HISTORY_ENTRY_LIMIT = 80;
export const HISTORY_ENTRY_MAX_SERIALIZED_BYTES = 2_000_000;

export type HistoryPersistenceWriteResult =
  | { ok: true }
  | { ok: false; reason: 'invalid' | 'over-size' | 'unavailable' };

/**
 * The browser copy of the desktop state file. Older copies also carry the calculator shell's mode and stored variables
 * (`currentMode`, `variableMemory`), retired by OLD-CODE-REMOVAL (2026-12-04): they are ignored on read and dropped by
 * the next write.
 */
type WebPreviewState = {
  settings: Settings;
  history: unknown[];
  calculatorMemory: CalculatorMemorySnapshot | null;
  calculatorMemoryRemovedCount?: number;
  /** The stored memory's rows changed on read (rows removed, or retired fields dropped): its cleanup writes back. */
  calculatorMemoryChanged?: boolean;
};

function hasTauriRuntime() {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

async function optionalInvoke<T>(command: string, args?: Record<string, unknown>) {
  if (!hasTauriRuntime()) {
    return null;
  }

  return invoke<T>(command, args);
}

function emptyWebPreviewState(): WebPreviewState {
  return {
    settings: DEFAULT_SETTINGS,
    history: [],
    calculatorMemory: null,
  };
}

function getWebPreviewStorage(): Storage | null {
  if (typeof window === 'undefined') {
    return null;
  }

  try {
    return window.localStorage;
  } catch {
    return null;
  }
}

const LEGACY_HISTORY_RESULT_FIELDS = [
  'resolvedInputLatex',
  'resultLatex',
  'exactSupplementLatex',
  'approxText',
  'detailSections',
  'systemReadback',
  'answerDomain',
  'solutionKind',
  'variableSubstitutions',
  'resultDocumentOmissionReason',
] as const;

/**
 * Fields older History rows carry for workspaces and settings G1 STRIP1 and OLD-CODE-REMOVAL removed (2026-12-04): the
 * seeds and screens of Calculate, Trigonometry, Statistics, Geometry, Matrix, Vector, the old Equation and old
 * Calculus, and the removed settings. Rows keep loading; these fields are dropped on load and the cleaned row is
 * written back. Old Calculus's own rows are removed: their mode no longer exists.
 */
const RETIRED_HISTORY_ENTRY_FIELDS = [
  'calculusScreen',
  'calculusSeed',
  'calculateScreen',
  'calculateSeed',
  'geometryScreen',
  'geometrySeed',
  'trigScreen',
  'trigSeed',
  'statisticsScreen',
  'statisticsSeed',
  'matrixSeed',
  'vectorSeed',
  'equationScreen',
  'equationSeed',
  'equationSolveTarget',
  'equationAnswerMode',
  'equationDomainIntent',
  'complexExactForm',
  'numericInterval',
] as const;

const RETIRED_REPLAY_SNAPSHOT_FIELDS = [
  'historyInspectorNotationMode',
  'angleUnit',
  'equationAnswerMode',
  'equationDomainIntent',
  'complexExactForm',
] as const;

function hasRetiredHistoryFields(row: unknown) {
  if (!isRecord(row)) return false;
  return RETIRED_HISTORY_ENTRY_FIELDS.some((field) => Object.prototype.hasOwnProperty.call(row, field))
    || (isRecord(row.replaySnapshot)
      && RETIRED_REPLAY_SNAPSHOT_FIELDS.some((field) =>
        Object.prototype.hasOwnProperty.call(row.replaySnapshot, field)));
}

export { HISTORY_CANONICAL_CLEANUP_NOTICE } from './result-cleanup-notice';

export type HistoryLoadResult = {
  entries: HistoryEntry[];
  removedCount: number;
  pendingNoticeCount?: number;
  /** The one-time Equation-retirement wipe cleared this many stored entries on this load. */
  retirementWipedCount?: number;
};

type ParsedHistoryLedger = HistoryLoadResult & {
  storageRows: unknown[];
  changed: boolean;
};

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function hasHistoryEnvelope(value: unknown): value is Record<string, unknown> {
  if (!isRecord(value)) return false;
  return typeof value.id === 'string'
    && value.id.trim().length > 0
    && modeIdSchema.safeParse(value.mode).success
    && typeof value.inputLatex === 'string'
    && typeof value.timestamp === 'string'
    && value.timestamp.trim().length > 0;
}

/** The current result format. Rows of an older format (V1–V6) are removed with the notice; rows of a newer one are kept unread. */
const CURRENT_RESULT_VERSION = 7;

function isFutureHistoryRow(value: unknown) {
  if (!hasHistoryEnvelope(value) || !isRecord(value.resultDocument)) return false;
  const version = value.resultDocument.version;
  return typeof version === 'number' && Number.isInteger(version) && version > CURRENT_RESULT_VERSION;
}

function sanitizeCurrentHistoryEntry(value: unknown): HistoryEntry | null {
  if (!isRecord(value)) {
    return null;
  }
  const sanitized: Record<string, unknown> = { ...value };
  for (const field of [...LEGACY_HISTORY_RESULT_FIELDS, ...RETIRED_HISTORY_ENTRY_FIELDS]) {
    Reflect.deleteProperty(sanitized, field);
  }
  if (isRecord(sanitized.replaySnapshot)) {
    const replaySnapshot: Record<string, unknown> = { ...sanitized.replaySnapshot };
    for (const field of RETIRED_REPLAY_SNAPSHOT_FIELDS) {
      Reflect.deleteProperty(replaySnapshot, field);
    }
    sanitized.replaySnapshot = replaySnapshot;
  }
  const parsed = historyEntrySchema.safeParse(sanitized);
  if (!parsed.success || !hasValidHistoryResultDocument(sanitized)) return null;
  const validation = validateCanonicalResultDocument(sanitized.resultDocument);
  if (!validation.ok || validation.validated.value.outcomeKind !== 'success') return null;
  sanitized.resultDocument = validation.validated.value;
  return sanitized as HistoryEntry;
}

export function parseHistoryLedger(payload: unknown): ParsedHistoryLedger {
  if (!Array.isArray(payload)) {
    return { entries: [], storageRows: [], removedCount: 0, changed: payload !== undefined };
  }

  const classified: Array<
    | { kind: 'current'; value: HistoryEntry; changed: boolean }
    | { kind: 'future'; value: unknown }
  > = [];
  let removedCount = 0;
  for (const row of payload) {
    if (isFutureHistoryRow(row)) {
      classified.push({ kind: 'future', value: row });
      continue;
    }
    const current = sanitizeCurrentHistoryEntry(row);
    if (!current) {
      removedCount += 1;
      continue;
    }
    const changed = LEGACY_HISTORY_RESULT_FIELDS.some((field) =>
      isRecord(row) && Object.prototype.hasOwnProperty.call(row, field))
      || hasRetiredHistoryFields(row);
    classified.push({ kind: 'current', value: current, changed });
  }

  let visibleCount = 0;
  const retained = classified.filter((row, index) => {
    if (row.kind === 'future') return true;
    const currentAfter = classified.slice(index + 1)
      .filter((candidate) => candidate.kind === 'current').length;
    const keep = currentAfter < HISTORY_ENTRY_LIMIT;
    if (keep) visibleCount += 1;
    return keep;
  });
  const entries = retained.flatMap((row) => row.kind === 'current' ? [row.value] : []);
  const storageRows = retained.map((row) => row.value);
  const changed = removedCount > 0
    || classified.some((row) => row.kind === 'current' && row.changed)
    || visibleCount !== classified.filter((row) => row.kind === 'current').length;
  return { entries, storageRows, removedCount, changed };
}

function parseCalculatorMemory(payload: unknown): CalculatorMemorySnapshot | null {
  if (!payload || typeof payload !== 'object') {
    return null;
  }

  const candidate = payload as Record<string, unknown>;
  const ledger = parseHistoryLedger(candidate.history);
  const history = ledger.entries;
  const parsed = calculatorMemorySnapshotSchema.safeParse({
    ...candidate,
    currentMode: 'calculate',
    previousNonGuideMode: 'calculate',
    history,
    ...(ledger.removedCount > 0 ? { ansLatex: '0' } : {}),
    displayOutcome: null,
    session: {},
  });
  if (!parsed.success) {
    return null;
  }

  return {
    ...parsed.data,
    history,
  };
}

function serializedByteLength(value: unknown): number | null {
  try {
    const serialized = JSON.stringify(value);
    return typeof serialized === 'string'
      ? new TextEncoder().encode(serialized).byteLength
      : null;
  } catch {
    return null;
  }
}

function readWebPreviewState(): WebPreviewState {
  const storage = getWebPreviewStorage();
  if (!storage) {
    return emptyWebPreviewState();
  }

  const current = storage.getItem(WEB_PREVIEW_APP_STATE_STORAGE_KEY);
  const key = current === null ? LEGACY_WEB_PREVIEW_APP_STATE_STORAGE_KEY : WEB_PREVIEW_APP_STATE_STORAGE_KEY;
  const raw = current ?? storage.getItem(LEGACY_WEB_PREVIEW_APP_STATE_STORAGE_KEY);
  if (!raw) {
    return emptyWebPreviewState();
  }

  try {
    const payload = JSON.parse(raw) as Record<string, unknown>;
    const settings = settingsSchema.safeParse(payload.settings);

    const memoryLedger = isRecord(payload.calculatorMemory) ? parseHistoryLedger(payload.calculatorMemory.history) : undefined;
    return {
      settings: settings.success ? settings.data : DEFAULT_SETTINGS,
      history: Array.isArray(payload.history) ? payload.history : [],
      calculatorMemory: parseCalculatorMemory(payload.calculatorMemory),
      calculatorMemoryRemovedCount: memoryLedger?.removedCount ?? 0,
      calculatorMemoryChanged: memoryLedger?.changed ?? false,
    };
  } catch {
    storage.removeItem(key);
    return emptyWebPreviewState();
  }
}

function writeWebPreviewState(updater: (state: WebPreviewState) => WebPreviewState): WebPreviewState {
  const storage = getWebPreviewStorage();
  const nextState = updater(readWebPreviewState());
  storage?.setItem(WEB_PREVIEW_APP_STATE_STORAGE_KEY, JSON.stringify({
    version: 1,
    settings: nextState.settings,
    history: parseHistoryLedger(nextState.history).storageRows,
    calculatorMemory: nextState.calculatorMemory,
  }));
  // Reached only when the write succeeded: the state now lives under the new key.
  storage?.removeItem(LEGACY_WEB_PREVIEW_APP_STATE_STORAGE_KEY);
  return nextState;
}

/**
 * Writes back one loader's cleanup and leaves the other field as stored. History and calculator memory load at the
 * same time and each counts the rows it removes for the notice; a full write would also clean the other field, and its
 * loader would then count nothing.
 */
function writeWebPreviewCleanup(field: 'history' | 'calculatorMemory', value: unknown) {
  const storage = getWebPreviewStorage();
  if (!storage) return;
  const state = readWebPreviewState();
  let stored: Record<string, unknown> = {};
  try {
    const raw = storage.getItem(WEB_PREVIEW_APP_STATE_STORAGE_KEY) ?? storage.getItem(LEGACY_WEB_PREVIEW_APP_STATE_STORAGE_KEY);
    const parsed: unknown = raw ? JSON.parse(raw) : {};
    if (isRecord(parsed)) stored = parsed;
  } catch { /* Corrupt state was already cleared by the read above. */ }
  storage.setItem(WEB_PREVIEW_APP_STATE_STORAGE_KEY, JSON.stringify({
    version: 1,
    settings: state.settings,
    history: field === 'history' ? value : (Array.isArray(stored.history) ? stored.history : []),
    calculatorMemory: field === 'calculatorMemory' ? value : (stored.calculatorMemory ?? null),
  }));
  storage.removeItem(LEGACY_WEB_PREVIEW_APP_STATE_STORAGE_KEY);
}

export async function bootApp(): Promise<AppBootstrap> {
  const payload = await optionalInvoke<AppBootstrap>('boot_app');
  if (!payload) {
    const state = readWebPreviewState();
    return {
      settings: state.settings,
      historyCount: parseHistoryLedger(state.history).entries.length,
      version: 'web-preview',
    };
  }

  return appBootstrapSchema.parse(payload);
}

/**
 * The settings as another window of this browser saved them, when what changed in the storage (`changed`) holds them.
 * Null on the desktop, which has one window, and when nothing is saved.
 */
export function settingsOfOtherWindows(changed: string | null): Settings | null {
  const raw = hasTauriRuntime() || changed !== WEB_PREVIEW_APP_STATE_STORAGE_KEY ? null : getWebPreviewStorage()?.getItem(WEB_PREVIEW_APP_STATE_STORAGE_KEY);
  if (!raw) return null;
  try { return settingsSchema.parse((JSON.parse(raw) as { settings?: unknown }).settings); } catch { return null; }
}

export async function persistSettings(settingsPatch: SettingsPatch): Promise<Settings> {
  const payload = await optionalInvoke<Settings>('save_settings', {
    patch: settingsPatch,
  });
  if (payload) {
    return settingsSchema.parse(payload);
  }

  return writeWebPreviewState((state) => ({
    ...state,
    settings: settingsSchema.parse({
      ...state.settings,
      ...settingsPatch,
    }),
  })).settings;
}

export async function loadHistoryEntriesWithCleanup(): Promise<HistoryLoadResult> {
  const nativePayload = await optionalInvoke<unknown[]>('load_history');
  const browserState = nativePayload ? null : readWebPreviewState();
  if (historyRetirementWipeOwed()) {
    const stored = nativePayload ?? browserState?.history;
    if (nativePayload) await optionalInvoke('replace_history', { entries: [] });
    else writeWebPreviewState((state) => ({ ...state, history: [] }));
    markHistoryRetirementWipeDone();
    return { entries: [], removedCount: 0, pendingNoticeCount: 0,
      retirementWipedCount: Array.isArray(stored) ? stored.length : 0 };
  }
  const parsed = parseHistoryLedger(nativePayload ?? browserState?.history);
  if (parsed.changed) {
    if (nativePayload) {
      await optionalInvoke('replace_history', { entries: parsed.storageRows });
    } else {
      writeWebPreviewCleanup('history', parsed.storageRows);
    }
  }
  return { entries: parsed.entries, removedCount: parsed.removedCount,
    pendingNoticeCount: rememberResultCleanup('history', parsed.removedCount) };
}

export function prepareHistoryEntryForPersistence(
  entry: HistoryEntry,
): { ok: true; entry: HistoryEntry } | { ok: false; reason: 'invalid' | 'over-size' } {
  if (!historyEntrySchema.safeParse(entry).success || !hasValidHistoryResultDocument(entry)) {
    return { ok: false, reason: 'invalid' };
  }
  const entryBytes = serializedByteLength(entry);
  if (entryBytes === null) return { ok: false, reason: 'invalid' };
  return entryBytes <= HISTORY_ENTRY_MAX_SERIALIZED_BYTES ? { ok: true, entry } : { ok: false, reason: 'over-size' };
}

export async function appendHistoryEntry(
  entry: HistoryEntry,
): Promise<HistoryPersistenceWriteResult> {
  const prepared = prepareHistoryEntryForPersistence(entry);
  if (!prepared.ok) return prepared;
  const persistedEntry = prepared.entry;

  try {
    if (hasTauriRuntime()) {
      await optionalInvoke('append_history', { entry: persistedEntry });
      return { ok: true };
    }

    if (!getWebPreviewStorage()) {
      return { ok: false, reason: 'unavailable' };
    }

    writeWebPreviewState((state) => ({
      ...state,
      history: [...state.history, persistedEntry],
    }));
    return { ok: true };
  } catch {
    return { ok: false, reason: 'unavailable' };
  }
}

export async function clearHistoryEntries() {
  if (hasTauriRuntime()) {
    await optionalInvoke('clear_history');
    return;
  }

  writeWebPreviewState((state) => ({
    ...state,
    history: state.history.filter(isFutureHistoryRow),
  }));
}

export async function deleteHistoryEntry(id: string) {
  if (hasTauriRuntime()) {
    await optionalInvoke('delete_history_entry', { id });
    return;
  }

  writeWebPreviewState((state) => ({
    ...state,
    history: state.history.filter((entry) => !isRecord(entry) || entry.id !== id),
  }));
}

export async function loadCalculatorMemorySnapshotWithCleanup(): Promise<{
  snapshot: CalculatorMemorySnapshot | null;
  removedCount: number;
  pendingNoticeCount: number;
}> {
  const payload = await optionalInvoke<CalculatorMemorySnapshot | null>('load_calculator_memory');
  if (hasTauriRuntime()) {
    const ledger = isRecord(payload) ? parseHistoryLedger(payload.history) : undefined;
    const removedCount = ledger?.removedCount ?? 0;
    const snapshot = parseCalculatorMemory(payload);
    if (snapshot && ledger?.changed) await optionalInvoke('save_calculator_memory', { snapshot });
    return { snapshot, removedCount, pendingNoticeCount: rememberResultCleanup('memory', removedCount) };
  }
  const state = readWebPreviewState();
  const removedCount = state.calculatorMemoryRemovedCount ?? 0;
  if (state.calculatorMemoryChanged) {
    // One atomic localStorage replacement; a failed write leaves the original
    // intact so the next load can safely repeat cleanup.
    writeWebPreviewCleanup('calculatorMemory', state.calculatorMemory);
  }
  return { snapshot: state.calculatorMemory, removedCount, pendingNoticeCount: rememberResultCleanup('memory', removedCount) };
}

export async function persistCalculatorMemorySnapshot(
  snapshot: CalculatorMemorySnapshot,
): Promise<CalculatorMemorySnapshot | null> {
  const parsed = parseCalculatorMemory(snapshot);
  if (!parsed) {
    return null;
  }

  if (hasTauriRuntime()) {
    const payload = await optionalInvoke<CalculatorMemorySnapshot | null>('save_calculator_memory', {
      snapshot: parsed,
    });
    return parseCalculatorMemory(payload);
  }

  return writeWebPreviewState((state) => ({
    ...state,
    calculatorMemory: parsed,
  })).calculatorMemory;
}

export async function clearCalculatorMemorySnapshot() {
  if (hasTauriRuntime()) {
    await optionalInvoke('clear_calculator_memory');
    return;
  }

  writeWebPreviewState((state) => ({
    ...state,
    calculatorMemory: null,
  }));
}
