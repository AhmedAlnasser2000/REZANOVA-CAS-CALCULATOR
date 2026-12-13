// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';

import { isNotebookRichDocument } from './model';
import { isNotebookRichDocumentV6 } from './compatibility';
import { migrateNotebookDocumentV6 } from './migrate-v6';
import type { NotebookRichDocumentV6 } from './compatibility';
import { NOTEBOOK_RICH_DOCUMENT_VERSION } from './types';

describe('Notebook rich document V6 migration', () => {
  it('preserves V6 content while adding the default V8 page contract', () => {
    const version6: NotebookRichDocumentV6 = {
      version: 6,
      id: 'notebook.v6',
      title: 'Structured draft',
      createdAt: '2026-07-14T00:00:00.000Z',
      updatedAt: '2026-07-14T01:00:00.000Z',
      selectedNodeId: 'paragraph.1',
      content: [{
        type: 'section',
        id: 'section.1',
        title: 'Preserved section',
        accentColor: '#84bfe8',
        content: [{ type: 'paragraph', id: 'paragraph.1' }],
      }],
    };

    expect(isNotebookRichDocumentV6(version6)).toBe(true);
    const migrated = migrateNotebookDocumentV6(version6);
    expect(migrated).toMatchObject({ ...version6, version: NOTEBOOK_RICH_DOCUMENT_VERSION });
    expect(migrated.pageSetup).toEqual({
      paperSize: 'a4',
      orientation: 'portrait',
      marginsPt: { top: 72, right: 72, bottom: 72, left: 72 },
    });
    expect(isNotebookRichDocument(migrated)).toBe(true);
  });
});
