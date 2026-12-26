// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { randomToken } from '../random-token';
import {
  cloneNotebookStoredRecordV1,
  createNotebookVersionSnapshotV1,
  migrateNotebookStoredRecordV1,
  type NotebookStoredRecordV1,
} from './contracts';
import { NOTEBOOK_RICH_DOCUMENT_VERSION } from '../document/types';
import { createIndexedDbNotebookPorts } from './indexed-db';
import {
  createInMemoryNotebookAssetPort,
  createInMemoryNotebookLibraryPort,
  type NotebookAssetPort,
  type NotebookLibraryPort,
  type NotebookPackagePort,
} from './port';
import { createTauriNotebookPorts } from './tauri';
import { createUnsavedCopies, type UnsavedCopies } from './unsaved-copies';

export const NOTEBOOK_WARM_RECORD_MAX_BYTES = 16 * 1024 * 1024;

function fitsConservativeWarmBudget(value: unknown, budget: number) {
  let estimatedBytes = 0;
  const reserve = (bytes: number) => {
    estimatedBytes += bytes;
    return estimatedBytes < budget;
  };
  const visit = (candidate: unknown): boolean => {
    if (candidate === null) return reserve(4);
    if (typeof candidate === 'boolean') return reserve(5);
    if (typeof candidate === 'number') return reserve(24);
    if (typeof candidate === 'string') {
      const remaining = budget - estimatedBytes - 2;
      return candidate.length < remaining / 3 && reserve(2 + candidate.length * 3);
    }
    if (Array.isArray(candidate)) {
      if (!reserve(2 + candidate.length)) return false;
      return candidate.every(visit);
    }
    if (candidate && typeof candidate === 'object') {
      const entries = Object.entries(candidate);
      if (!reserve(2 + entries.length)) return false;
      return entries.every(([key, entry]) => visit(key) && visit(entry));
    }
    return false;
  };
  return visit(value);
}

function cloneWarmRecord(record: NotebookStoredRecordV1) {
  return typeof structuredClone === 'function'
    ? structuredClone(record)
    : cloneNotebookStoredRecordV1(record);
}

export type NotebookLibraryService = {
  asset: NotebookAssetPort;
  library: NotebookLibraryPort;
  package: NotebookPackagePort | null;
  loadRecord(libraryId: string): Promise<NotebookStoredRecordV1 | null>;
  saveRecord(
    record: NotebookStoredRecordV1,
    options?: Parameters<NotebookLibraryPort['save']>[1],
  ): Promise<NotebookStoredRecordV1>;
  /** Keeps what is not saved yet, at once: the page may be gone a moment later. The next loadRecord saves it. */
  keepUnsaved(record: NotebookStoredRecordV1): void;
  rememberWarmRecord(record: NotebookStoredRecordV1, dirty?: boolean): void;
  isWarmRecordDirty(libraryId: string): boolean;
  isSchemaUpgradePending(libraryId: string): boolean;
  forgetWarmRecord(libraryId?: string): void;
};

export function createNotebookLibraryService(options: {
  asset?: NotebookAssetPort;
  library?: NotebookLibraryPort;
  package?: NotebookPackagePort | null;
  unsaved?: UnsavedCopies | null;
} = {}): NotebookLibraryService {
  const asset = options.asset ?? createInMemoryNotebookAssetPort();
  const unsaved = options.unsaved ?? null;
  const stored = options.library ?? createInMemoryNotebookLibraryPort();
  const library: NotebookLibraryPort = unsaved ? {
    ...stored,
    deletePermanently: async (libraryId) => { await stored.deletePermanently(libraryId); await unsaved.forgetAll(libraryId); },
  } : stored;
  const packagePort = options.package ?? null;
  let warmRecord: {
    dirty: boolean;
    record: NotebookStoredRecordV1;
    schemaUpgradePending: boolean;
  } | null = null;
  const schemaUpgradePending = new Map<string, boolean>();
  const pendingSaves = new Map<string, Promise<NotebookStoredRecordV1>>();
  /** The time of the save on its way, and what was kept last beside it. */
  const savingAt = new Map<string, string>(); const kept = new Map<string, object>();

  /** Puts back what earlier pages left unsaved, and saves it. */
  async function withUnsaved(loaded: NotebookStoredRecordV1): Promise<NotebookStoredRecordV1> {
    let current = loaded; const { libraryId } = loaded;
    for (const copy of await unsaved?.left(libraryId) ?? []) {
      const left = migrateNotebookStoredRecordV1(copy.record);
      // A copy of a later version of the app waits for that version.
      if (!left) continue;
      if (JSON.stringify(left.document) !== JSON.stringify(current.document)) {
        const goesOn = current.revision === left.revision || (current.revision === left.revision + 1 && current.savedAt === copy.savingAt);
        if (goesOn) {
          current = await library.save({ ...left, revision: current.revision + 1, savedAt: new Date().toISOString() }, { expectedRevision: current.revision });
          schemaUpgradePending.set(libraryId, false);
        } else {
          // Another window saved this notebook since: its text stays, and this one goes among the notebook's versions.
          await library.saveVersion(createNotebookVersionSnapshotV1(left, { createdAt: copy.leftAt, reason: 'before-restore', snapshotId: `snapshot.${randomToken()}` }));
        }
      }
      await unsaved?.forget(libraryId, copy.page);
    }
    return current;
  }

  return {
    asset,
    library,
    package: packagePort,
    async loadRecord(libraryId) {
      const pending = pendingSaves.get(libraryId);
      if (pending) {
        try {
          schemaUpgradePending.set(libraryId, false);
          return cloneNotebookStoredRecordV1(await pending);
        } catch {
          // The warm in-memory revision remains the recovery source below.
        }
      }
      if (warmRecord?.record.libraryId === libraryId) {
        schemaUpgradePending.set(libraryId, warmRecord.schemaUpgradePending);
        return cloneWarmRecord(warmRecord.record);
      }
      const loaded = await library.load(libraryId);
      if (!loaded) return null;
      schemaUpgradePending.set(
        libraryId,
        (library.loadedDocumentVersion(libraryId) ?? NOTEBOOK_RICH_DOCUMENT_VERSION)
          < NOTEBOOK_RICH_DOCUMENT_VERSION,
      );
      // What cannot be put back now stays for the next time; the notebook opens as it was saved.
      return unsaved ? withUnsaved(loaded).catch(() => loaded) : loaded;
    },
    saveRecord(record, saveOptions) {
      const operation = library.save(record, saveOptions); const covered = kept.get(record.libraryId);
      pendingSaves.set(record.libraryId, operation); savingAt.set(record.libraryId, record.savedAt);
      void operation.then(() => {
        // This save holds what was kept before it began, but not what was kept since.
        if (covered && kept.get(record.libraryId) === covered) { kept.delete(record.libraryId); void unsaved?.forget(record.libraryId).catch(() => undefined); }
        schemaUpgradePending.set(record.libraryId, false);
        if (warmRecord?.record.libraryId === record.libraryId) {
          warmRecord = null;
        }
      }, () => {}).finally(() => {
        if (pendingSaves.get(record.libraryId) === operation) {
          pendingSaves.delete(record.libraryId); savingAt.delete(record.libraryId);
        }
      });
      return operation;
    },
    keepUnsaved(record) {
      kept.set(record.libraryId, {});
      unsaved?.keep({ libraryId: record.libraryId, leftAt: new Date().toISOString(), record, savingAt: savingAt.get(record.libraryId) ?? null });
    },
    rememberWarmRecord(record, dirty = false) {
      if (record.assetIds.length > 0) {
        warmRecord = null;
        return;
      }
      warmRecord = fitsConservativeWarmBudget(record, NOTEBOOK_WARM_RECORD_MAX_BYTES)
        ? {
            dirty,
            record: cloneWarmRecord(record),
            schemaUpgradePending: schemaUpgradePending.get(record.libraryId) ?? false,
          }
        : null;
    },
    isWarmRecordDirty(libraryId) {
      return warmRecord?.record.libraryId === libraryId && warmRecord.dirty;
    },
    isSchemaUpgradePending(libraryId) {
      return schemaUpgradePending.get(libraryId) ?? false;
    },
    forgetWarmRecord(libraryId) {
      if (!libraryId || warmRecord?.record.libraryId === libraryId) {
        warmRecord = null;
      }
    },
  };
}

let defaultService: NotebookLibraryService | null = null;

export function getDefaultNotebookLibraryService(): NotebookLibraryService {
  if (defaultService) {
    return defaultService;
  }
  const unsaved = globalThis.indexedDB ? createUnsavedCopies(globalThis.indexedDB) : null;
  if (typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window) {
    const ports = createTauriNotebookPorts();
    defaultService = createNotebookLibraryService({ ...ports, unsaved });
    return defaultService;
  }
  if (globalThis.indexedDB) {
    const ports = createIndexedDbNotebookPorts();
    defaultService = createNotebookLibraryService({ ...ports, unsaved });
    return defaultService;
  }
  defaultService = createNotebookLibraryService();
  return defaultService;
}
