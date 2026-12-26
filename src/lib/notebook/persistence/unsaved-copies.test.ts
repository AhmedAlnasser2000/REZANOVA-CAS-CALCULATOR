// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { IDBFactory, IDBKeyRange } from 'fake-indexeddb';
import { beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';
import { createNotebookRichDocument } from '../document/model';
import { createNotebookStoredRecordV1, type NotebookStoredRecordV1 } from './contracts';
import { createInMemoryNotebookLibraryPort, type NotebookLibraryPort } from './port';
import { createNotebookLibraryService } from './service';
import { createUnsavedCopies } from './unsaved-copies';

const ID = 'notebook.1'; const AT = '2026-12-26T10:00:00.000Z';
function record(text: string, revision = 1, savedAt = AT): NotebookStoredRecordV1 {
  const document = createNotebookRichDocument({ idPrefix: ID, now: () => new Date(AT), title: 'Notes' });
  document.content[0] = { type: 'paragraph', id: `${ID}.p`, content: [{ type: 'text', text }] };
  return { ...createNotebookStoredRecordV1(document, { libraryId: ID, savedAt }), revision };
}
const textOf = (found: NotebookStoredRecordV1 | null) => JSON.stringify(found?.document.content[0]).match(/"text":"([^"]*)"/u)?.[1];

let indexedDb: IDBFactory; let library: NotebookLibraryPort;
beforeAll(() => { vi.stubGlobal('IDBKeyRange', IDBKeyRange); });
beforeEach(() => { indexedDb = new IDBFactory(); library = createInMemoryNotebookLibraryPort([record('first')]); });
/** A page with the same library and the same copies as every other page. */
async function page(port: NotebookLibraryPort = library) {
  const unsaved = createUnsavedCopies(indexedDb); await unsaved.left(ID);
  return createNotebookLibraryService({ library: port, unsaved });
}
const copies = () => createUnsavedCopies(indexedDb).left(ID);

describe('what a page leaves unsaved', () => {
  it('is saved and shown by the next page, once', async () => {
    (await page()).keepUnsaved(record('first and last words'));
    const found = await (await page()).loadRecord(ID); expect(textOf(found)).toBe('first and last words'); expect(found?.revision).toBe(2);
    expect(textOf(await library.load(ID))).toBe('first and last words'); expect(await copies()).toEqual([]);
    expect((await (await page()).loadRecord(ID))?.revision).toBe(2);
  });

  it('goes on after a save that was still on its way, whether that save arrived or not', async () => {
    for (const arrives of [true, false]) {
      library = createInMemoryNotebookLibraryPort([record('first')]); const gone = { ...library, save: () => new Promise<never>(() => undefined) };
      const leaving = await page(gone); const onItsWay = record('first and', 2, '2026-12-26T10:00:05.000Z'); void leaving.saveRecord(onItsWay, { expectedRevision: 1 });
      if (arrives) await library.save(onItsWay);
      leaving.keepUnsaved(record('first and last words'));
      expect(textOf(await (await page()).loadRecord(ID)), String(arrives)).toBe('first and last words');
    }
  });

  it('never replaces what another window saved since: it goes among the versions', async () => {
    (await page()).keepUnsaved(record('mine')); await library.save(record('theirs', 2, '2026-12-26T10:00:09.000Z'));
    expect(textOf(await (await page()).loadRecord(ID))).toBe('theirs');
    expect((await library.listVersions(ID)).map((version) => textOf(version.record))).toEqual(['mine']); expect(await copies()).toEqual([]);
  });

  it('is kept from both of two windows: the newer one is shown, the older one goes among the versions', async () => {
    const now = vi.spyOn(Date.prototype, 'toISOString'); now.mockReturnValue('2026-12-26T10:00:02.000Z'); (await page()).keepUnsaved(record('second'));
    now.mockReturnValue('2026-12-26T10:00:01.000Z'); (await page()).keepUnsaved(record('one')); now.mockRestore();
    expect((await copies()).map(({ record: { document } }) => JSON.stringify(document).includes('second'))).toEqual([true, false]);
    expect(textOf(await (await page()).loadRecord(ID))).toBe('second');
    expect((await library.listVersions(ID)).map((version) => textOf(version.record))).toEqual(['one']);
  });

  it('is removed when the page stays and saves it, but not when more was typed since', async () => {
    const staying = await page(); staying.keepUnsaved(record('one')); await staying.saveRecord(record('one', 2), { expectedRevision: 1 });
    await expect.poll(copies).toEqual([]);
    let arrive = () => undefined as void; const slow = await page({ ...library, save: async (next) => { await new Promise<void>((go) => { arrive = go; }); return next; } });
    slow.keepUnsaved(record('two', 2)); const saving = slow.saveRecord(record('two', 3)); slow.keepUnsaved(record('two and more', 2)); arrive(); await saving;
    await new Promise((later) => { setTimeout(later, 20); }); expect(await copies()).toHaveLength(1);
  });

  it('stays for the next time when it cannot be saved, and the notebook opens as it was', async () => {
    (await page()).keepUnsaved(record('last words')); const full = { ...library, save: () => Promise.reject(new Error('full')) };
    expect(textOf(await (await page(full)).loadRecord(ID))).toBe('first'); expect(await copies()).toHaveLength(1);
    expect(textOf(await (await page()).loadRecord(ID))).toBe('last words');
  });

  it('goes with a notebook that is deleted for good', async () => {
    const service = await page(); service.keepUnsaved(record('secret')); await service.library.moveToTrash(ID); expect(await copies()).toHaveLength(1);
    await service.library.deletePermanently(ID); expect(await copies()).toEqual([]);
  });

  it('changes nothing in a browser that keeps nothing', async () => {
    const refuses = { open: () => { const request = {} as IDBOpenDBRequest; queueMicrotask(() => request.onerror?.call(request, new Event('error'))); return request; } } as unknown as IDBFactory;
    const service = createNotebookLibraryService({ library, unsaved: createUnsavedCopies(refuses) });
    service.keepUnsaved(record('lost')); expect(textOf(await service.loadRecord(ID))).toBe('first');
    await service.library.moveToTrash(ID); await service.library.deletePermanently(ID);
  });
});
