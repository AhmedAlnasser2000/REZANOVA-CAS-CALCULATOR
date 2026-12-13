// @vitest-environment jsdom
// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { Editor } from '@tiptap/core';
import StarterKit from '@tiptap/starter-kit';
import { AllSelection, TextSelection } from '@tiptap/pm/state';
import { describe, expect, it } from 'vitest';

import { createInMemoryNotebookAssetPort } from '../../../../lib/notebook';
import { createNotebookExtensions } from './extensions';

const CONTENT = {
  type: 'doc',
  content: [{
    type: 'paragraph',
    attrs: { id: 'paragraph.first' },
    content: [{ type: 'text', text: 'First paragraph' }],
  }, {
    type: 'paragraph',
    attrs: { id: 'paragraph.second' },
    content: [{ type: 'text', text: 'Second paragraph' }],
  }],
};

function notebookEditor() {
  return new Editor({
    extensions: createNotebookExtensions(() => undefined, createInMemoryNotebookAssetPort()),
    content: CONTENT,
  });
}

describe('Notebook undo and redo keep the user selection', () => {
  it('redo brings back the selection the user had when they undid the step', () => {
    const editor = notebookEditor();
    try {
      editor.commands.selectAll();
      editor.commands.toggleBold();
      expect(editor.state.selection).toBeInstanceOf(AllSelection);
      editor.commands.undo();
      expect(editor.state.selection).toBeInstanceOf(AllSelection);
      editor.commands.redo();
      expect(editor.state.selection).toBeInstanceOf(AllSelection);
      expect(editor.isActive('bold')).toBe(true);
    } finally {
      editor.destroy();
    }
  });

  it('undoing a redone step brings back the selection the user had when they redid it', () => {
    const editor = notebookEditor();
    try {
      editor.commands.setTextSelection({ from: 1, to: 6 });
      editor.commands.toggleBold();
      editor.commands.undo();
      editor.commands.setTextSelection({ from: 20, to: 26 });
      editor.commands.redo();
      // Redo restores the selection from the moment of the undo.
      expect(editor.state.selection.toJSON()).toEqual({ type: 'text', anchor: 1, head: 6 });
      editor.commands.setTextSelection({ from: 9, to: 18 });
      editor.commands.undo();
      // Undoing the redone step restores the selection from the moment of the redo.
      // Both values match plain prosemirror-history 1.5.1 run on the same steps.
      expect(editor.state.selection.toJSON()).toEqual({ type: 'text', anchor: 20, head: 26 });
    } finally {
      editor.destroy();
    }
  });

  it('leaves the history choice alone when the document changed in between', () => {
    const editor = notebookEditor();
    try {
      editor.commands.selectAll();
      editor.commands.toggleBold();
      editor.commands.undo();
      // A change outside the history (as remote or bookkeeping updates are).
      editor.view.dispatch(editor.state.tr.insertText('!', 1).setMeta('addToHistory', false));
      editor.commands.redo();
      expect(editor.state.selection).not.toBeInstanceOf(AllSelection);
    } finally {
      editor.destroy();
    }
  });

  it('differs from plain ProseMirror history, which leaves a cursor near the change', () => {
    const editor = new Editor({ extensions: [StarterKit], content: CONTENT });
    try {
      editor.commands.selectAll();
      editor.commands.toggleBold();
      editor.commands.undo();
      editor.commands.redo();
      expect(editor.state.selection).toBeInstanceOf(TextSelection);
      expect(editor.state.selection.empty).toBe(true);
    } finally {
      editor.destroy();
    }
  });
});
