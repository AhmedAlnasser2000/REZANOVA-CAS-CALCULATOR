// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { Extension } from '@tiptap/core';
import { isHistoryTransaction, redoDepth, undoDepth } from '@tiptap/pm/history';
import type { Node as ProseMirrorNode } from '@tiptap/pm/model';
import { Plugin, PluginKey, Selection } from '@tiptap/pm/state';

// Since prosemirror-history 1.5.2, undo and redo leave a cursor near the change
// instead of the selection the user had. Notebook's inspector follows the selection,
// so Notebook keeps the earlier behaviour (user decision, 2026-12-03,
// NOTEBOOK-UI-TESTS1): redoing a step brings back the selection the user had when they
// undid it, and undoing a redone step brings back the selection they had when they
// redid it. A selection is restored only onto the exact document it was taken from;
// otherwise ProseMirror's choice stands.

type RememberedSelection = { doc: ProseMirrorNode; selection: Selection };

export const NotebookHistorySelection = Extension.create({
  name: 'notebookHistorySelection',

  addProseMirrorPlugins() {
    // Keyed by history depth: `forRedo` by the redo depth an undo produced, `forUndo`
    // by the undo depth a redo produced, which is where the matching step will be.
    const forRedo = new Map<number, RememberedSelection>();
    const forUndo = new Map<number, RememberedSelection>();

    return [new Plugin({
      key: new PluginKey('notebook-history-selection'),
      appendTransaction: (transactions, oldState, newState) => {
        if (!transactions.some(isHistoryTransaction)) {
          // A new edit clears the redo history, so nothing remembered for redo applies.
          if (transactions.some((transaction) => (
            transaction.docChanged && transaction.getMeta('addToHistory') !== false
          ))) {
            forRedo.clear();
          }
          return null;
        }

        const undid = redoDepth(newState) > redoDepth(oldState);
        const before = { doc: oldState.doc, selection: oldState.selection };
        const remembered = undid
          ? forUndo.get(undoDepth(oldState))
          : forRedo.get(redoDepth(oldState));
        if (undid) {
          forUndo.delete(undoDepth(oldState));
          forRedo.set(redoDepth(newState), before);
        } else {
          forRedo.delete(redoDepth(oldState));
          forUndo.set(undoDepth(newState), before);
        }

        if (!remembered || !newState.doc.eq(remembered.doc)) return null;
        const selection = Selection.fromJSON(newState.doc, remembered.selection.toJSON());
        if (selection.eq(newState.selection)) return null;
        return newState.tr.setSelection(selection).setMeta('addToHistory', false).scrollIntoView();
      },
    })];
  },
});
