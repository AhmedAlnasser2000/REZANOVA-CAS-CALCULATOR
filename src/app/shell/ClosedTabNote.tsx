// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { X } from 'lucide-react';
import { useLanguage } from '../../lib/language/language-context';
import type { ClosedNote } from './useClosedNoteEnd';

/** "Graphing 2 closed", with Undo (APP-FRAME1): in the tab strip's free part, or in a phone's list where the tab stood. */
export function ClosedTabNote({ inList = false, note, onDismiss, onUndo }: {
  inList?: boolean;
  note: ClosedNote;
  onDismiss: () => void;
  onUndo: () => void;
}) {
  const text = useLanguage().strings.shell.workspaceTabs; const [title, ...more] = note.titles; const item = inList ? 'menuitem' : undefined;
  return <div className="closed-tab-note" data-testid="closed-tab-note">
    <span>{more.length > 0 ? <span>{text.tabsClosed(note.titles.length)}</span> : <><span>{title}</span> {text.closedNote}</>}</span>
    <button onClick={onUndo} role={item} type="button">{text.undo}</button>
    {inList ? null : <button aria-label={text.hideNote} onClick={onDismiss} type="button"><X aria-hidden="true" size={13} /></button>}
  </div>;
}
