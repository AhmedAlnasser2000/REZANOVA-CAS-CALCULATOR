// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { useEffect, useLayoutEffect, useRef, useState, type KeyboardEvent, type ReactNode } from 'react';
import { createPortal } from 'react-dom';
import { useAnchoredLayer } from './anchored-layer';
import { useLightDismiss } from './useLightDismiss';

const ITEMS = '[role^="menuitem"]:not([disabled]):not([aria-disabled="true"])';

/**
 * What opens at a button (APP-FRAME1): a menu, or a small question. A press outside or Escape closes it, Tab too in a menu, and
 * Escape gives the focus back to the button. A page that takes the focus while it loads does not close it. In a menu
 * the arrow keys, Home and End walk through the entries; opened with the keyboard it starts on the first one. On an
 * upright phone it comes up from the bottom, under its name.
 */
export function AnchoredMenu({ align, button, children, className, fromKeyboard = false, label, onClose, role = 'menu', testId }: {
  align?: 'start' | 'end';
  button: HTMLElement;
  children: ReactNode;
  className?: string;
  fromKeyboard?: boolean;
  label: string;
  onClose: () => void;
  role?: 'menu' | 'alertdialog';
  testId?: string;
}) {
  const layerRef = useRef<HTMLDivElement | null>(null); const buttonRef = useRef<HTMLElement | null>(button);
  useLayoutEffect(() => { buttonRef.current = button; }, [button]);
  const [triggers] = useState(() => [buttonRef]);
  useAnchoredLayer({ align, findButton: () => buttonRef.current, layerRef, onGone: onClose, sheet: true });
  useLightDismiss({ open: true, onClose, layerRef, onlyTabLeaves: true, triggerRefs: triggers });
  const startOnFirst = useRef(fromKeyboard || role === 'alertdialog');
  // After a menu this one replaces has stopped listening: it would take the focus moving here for a reason to close.
  useEffect(() => {
    const layer = layerRef.current; const first = startOnFirst.current ? layer?.querySelector<HTMLElement>(role === 'menu' ? ITEMS : 'button') : null;
    (first ?? layer)?.focus({ preventScroll: true });
  }, [role]);

  const walk = (event: KeyboardEvent<HTMLDivElement>) => {
    if (event.key === 'Tab') {
      // The layer stands at the page's end, so Tab would leave the page. From a menu it goes on beside the button; a question keeps it.
      if (role === 'menu') { buttonRef.current?.focus(); onClose(); return; }
      const all = [...event.currentTarget.querySelectorAll<HTMLElement>('button:not(:disabled)')]; const now = all.indexOf(document.activeElement as HTMLElement);
      event.preventDefault(); all[(now + (event.shiftKey ? all.length - 1 : 1)) % all.length]?.focus(); return;
    }
    if (role !== 'menu') return;
    const items = [...event.currentTarget.querySelectorAll<HTMLElement>(ITEMS)]; const at = items.indexOf(document.activeElement as HTMLElement);
    const next = event.key === 'ArrowDown' ? (at + 1) % items.length : event.key === 'ArrowUp' ? (at <= 0 ? items.length : at) - 1
      : event.key === 'Home' ? 0 : event.key === 'End' ? items.length - 1 : -1;
    if (next < 0 || items.length === 0) return;
    event.preventDefault(); event.stopPropagation(); items[next]!.focus();
  };

  return createPortal(
    <div aria-label={label} className={`anchored-layer ${role === 'menu' ? 'anchored-menu' : 'anchored-question'}${className ? ` ${className}` : ''}`} data-testid={testId}
      onKeyDown={walk} ref={layerRef} role={role} style={{ left: 0, top: 0, visibility: 'hidden' }} tabIndex={-1}>
      {children}
    </div>,
    document.body,
  );
}
