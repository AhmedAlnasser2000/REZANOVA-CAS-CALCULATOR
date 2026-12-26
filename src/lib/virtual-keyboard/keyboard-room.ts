// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { isPhone } from '../device/phone';

/** Scrolls the list so that the whole row being typed in is seen, in a page marked `data-keyboard-room`. */
export function showTypedRow(field: Element | null) {
  if (field?.closest('[data-keyboard-room]')) field.closest('.graph-persisted-row, .graph-expression-row')?.scrollIntoView?.({ block: 'nearest' });
}

/**
 * Tells the page how much of a phone's screen the maths keyboard takes (APP-FRAME1): `--keyboard-height` on the document,
 * and `data-keyboard="open"` while it is open. Graphing then ends above the keys, with the row being typed and the graph
 * both in view. Only MathLive's documented `geometrychange`, `visible` and `boundingRect` are used. MathLive loads with
 * the first field, so the keyboard is looked for when a field takes the focus.
 */
export function watchKeyboardRoom(): () => void {
  const root = document.documentElement; let watched: typeof window.mathVirtualKeyboard | undefined;
  const place = () => {
    const height = watched?.visible && isPhone() ? Math.round(watched.boundingRect.height) : 0;
    if (height > 0) root.dataset.keyboard = 'open'; else delete root.dataset.keyboard;
    root.style.setProperty('--keyboard-height', `${height}px`);
    // The page has just become shorter: the row being typed in comes back into view.
    if (height > 0) requestAnimationFrame(() => showTypedRow(document.activeElement));
  };
  const find = () => {
    if (watched || typeof window.mathVirtualKeyboard?.addEventListener !== 'function') return;
    watched = window.mathVirtualKeyboard; watched.addEventListener('geometrychange', place); place();
  };
  find();
  document.addEventListener('focusin', find); window.addEventListener('resize', place);
  return () => {
    watched?.removeEventListener('geometrychange', place);
    document.removeEventListener('focusin', find); window.removeEventListener('resize', place);
    delete root.dataset.keyboard; root.style.removeProperty('--keyboard-height');
  };
}
