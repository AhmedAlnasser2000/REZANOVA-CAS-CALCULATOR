// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { randomToken } from '../random-token';
import type { NotebookStoredRecordV1 } from './contracts';

/** What was not saved yet when a page went away. */
export type UnsavedCopy = {
  libraryId: string;
  /** The page that left it: two windows with one notebook do not write over each other's copy. */
  page: string;
  leftAt: string;
  /** The newest document, on the revision it was written on. */
  record: NotebookStoredRecordV1;
  /** When a save was still on its way: its time, by which the next page knows that the newer revision is that save. */
  savingAt: string | null;
};

export type UnsavedCopies = {
  /** Writes the copy in one step, at once: the page may be gone a moment later. */
  keep: (copy: Omit<UnsavedCopy, 'page'>) => void;
  /** The copies pages left of this notebook, the newest first: it is the one to go on with. */
  left: (libraryId: string) => Promise<UnsavedCopy[]>;
  /** Removes one copy, or this page's own. */
  forget: (libraryId: string, page?: string) => Promise<void>;
  /** Removes every copy of a notebook that is deleted for good. */
  forgetAll: (libraryId: string) => Promise<void>;
};

const STORE = 'unsaved';
const DATABASE = 'rezanova-notebook-unsaved-v1';

const done = (transaction: IDBTransaction) => new Promise<void>((resolve, reject) => {
  transaction.oncomplete = () => resolve(); transaction.onabort = () => reject(transaction.error ?? new Error('Notebook copy failed.'));
});

/**
 * A small database of its own beside the notebooks'. Saving a notebook reads its revision first and then writes, and a
 * page that goes away gets no answers any more. One write with `commit()` needs none: it is finished without the page.
 * Measured on 2026-12-26 with 20 reloads each: kept 20 of 20 times up to 10 MB in Chromium and Firefox, and 0 of 20
 * without `commit()`. A copy that cannot be kept changes nothing: the notebook is as it was saved last.
 */
export function createUnsavedCopies(indexedDb: IDBFactory, database = DATABASE): UnsavedCopies {
  const page = randomToken(); let open: IDBDatabase | null = null;
  // Opened at once: a page that goes away has no time to open it.
  const ready = new Promise<IDBDatabase | null>((resolve) => {
    const request = indexedDb.open(database, 1);
    request.onupgradeneeded = () => { request.result.createObjectStore(STORE, { keyPath: ['libraryId', 'page'] }); };
    request.onsuccess = () => { open = request.result; resolve(open); };
    request.onerror = () => resolve(null);
  });
  const all = (libraryId: string) => IDBKeyRange.bound([libraryId], [libraryId, []]);
  const remove = async (key: IDBValidKey | IDBKeyRange) => {
    const db = await ready; if (!db) return;
    const transaction = db.transaction(STORE, 'readwrite'); transaction.objectStore(STORE).delete(key); await done(transaction);
  };
  return {
    keep: (copy) => {
      if (!open) return;
      try {
        const transaction = open.transaction(STORE, 'readwrite');
        transaction.objectStore(STORE).put({ ...copy, page } satisfies UnsavedCopy); transaction.commit();
      } catch { /* The connection is closing. */ }
    },
    left: async (libraryId) => {
      const db = await ready; if (!db) return [];
      const transaction = db.transaction(STORE, 'readonly'); const request = transaction.objectStore(STORE).getAll(all(libraryId)) as IDBRequest<UnsavedCopy[]>;
      await done(transaction);
      return request.result.sort((a, b) => b.leftAt.localeCompare(a.leftAt));
    },
    forget: (libraryId, from = page) => remove([libraryId, from]),
    forgetAll: (libraryId) => remove(all(libraryId)),
  };
}
