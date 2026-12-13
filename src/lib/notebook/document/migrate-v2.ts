// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { migrateNotebookDocumentV3 } from './migrate-v3';
import type { NotebookRichDocument } from './types';
import type { NotebookRichDocumentV2, NotebookRichDocumentV3 } from './compatibility';

export function migrateNotebookDocumentV2(
  document: NotebookRichDocumentV2,
): NotebookRichDocument {
  const version3: NotebookRichDocumentV3 = {
    ...document,
    version: 3,
  };
  return migrateNotebookDocumentV3(version3);
}
