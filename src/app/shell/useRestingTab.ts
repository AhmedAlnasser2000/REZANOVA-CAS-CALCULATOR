// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { useCallback, useEffect, useRef, useState, type FocusEvent, type PointerEvent } from 'react';
import type { WorkspaceInstanceId } from '../runtime/workspace-instances';

/** How long the mouse rests on a tab before its card shows. */
const REST_MS = 500;

export type RestingTab = { readonly id: WorkspaceInstanceId; readonly element: HTMLElement };

/** The tab the mouse rests on, or the keyboard has reached; a press, a key or leaving it ends that. */
export function useRestingTab() {
  const [resting, setResting] = useState<RestingTab | null>(null); const timer = useRef(0);
  const leave = useCallback(() => { window.clearTimeout(timer.current); setResting(null); }, []);
  useEffect(() => leave, [leave]);
  const wait = (id: WorkspaceInstanceId, element: HTMLElement) => { leave(); timer.current = window.setTimeout(() => setResting({ id, element }), REST_MS); };
  return {
    resting,
    leave,
    watch: (id: WorkspaceInstanceId) => ({
      onPointerEnter: (event: PointerEvent<HTMLElement>) => { if (event.pointerType !== 'touch') wait(id, event.currentTarget); },
      onPointerLeave: leave,
      onPointerDownCapture: leave,
      onKeyDownCapture: leave,
      onFocus: (event: FocusEvent<HTMLElement>) => { if (event.target.matches(':focus-visible')) wait(id, event.currentTarget); },
      onBlur: leave,
    }),
  };
}
