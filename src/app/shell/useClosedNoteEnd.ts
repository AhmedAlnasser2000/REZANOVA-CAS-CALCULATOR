// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { useEffect, useState } from 'react';

/** How long the note stays when nobody is at it. The tabs stay in the "+" list afterwards. */
const NOTE_MS = 10_000;

/** What the last closing took: its tabs' titles, and where the first one stood. */
export type ClosedNote = { titles: readonly string[]; index: number };

/** Ends the note after a while, but not while someone points at it, stands on it, or has the list open that shows it. */
export function useClosedNoteEnd(note: ClosedNote | null, listOpen: boolean, onEnd: () => void) {
  const [held, setHeld] = useState(false); const waiting = note !== null && !held && !listOpen;
  useEffect(() => {
    if (!waiting) return undefined;
    const timer = setTimeout(onEnd, NOTE_MS); return () => clearTimeout(timer);
  }, [note, onEnd, waiting]);
  if (note === null && held) setHeld(false);
  return { onBlur: () => setHeld(false), onFocus: () => setHeld(true), onPointerEnter: () => setHeld(true), onPointerLeave: () => setHeld(false) };
}
