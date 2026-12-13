// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { migrateNotebookDocumentV12 } from './migrate-v12';
import type { NotebookRichDocument } from './types';
import type { NotebookRichDocumentV11, NotebookRichDocumentV12 } from './compatibility';

/** V12 permits media widths normalized to one-thousandth of a percent. */
export function migrateNotebookDocumentV11(
  document: NotebookRichDocumentV11,
): NotebookRichDocument {
  const version12: NotebookRichDocumentV12 = {
    ...document,
    version: 12,
  };
  return migrateNotebookDocumentV12(version12);
}
