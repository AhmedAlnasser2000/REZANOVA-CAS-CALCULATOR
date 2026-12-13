// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { migrateNotebookDocumentV4 } from './migrate-v4';
import type { NotebookRichDocument } from './types';
import type { NotebookRichDocumentV3, NotebookRichDocumentV4 } from './compatibility';

/** Later versions add only optional marks/formatting, so V3 content stays unchanged. */
export function migrateNotebookDocumentV3(
  document: NotebookRichDocumentV3,
): NotebookRichDocument {
  const version4: NotebookRichDocumentV4 = {
    ...document,
    version: 4,
  };
  return migrateNotebookDocumentV4(version4);
}
