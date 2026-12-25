// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { useLayoutEffect, useRef, type RefObject } from 'react';

const EDGE = 8;
const GAP = 6;

type Box = { readonly left: number; readonly top: number; readonly right: number; readonly bottom: number };

/** Where a menu stands beside its button: on the wished side, on the other when there is only room there, and always inside the window. */
export function placeMenu(button: Box, menu: { width: number; height: number }, room: { width: number; height: number }, align: 'start' | 'end', side: 'under' | 'above' = 'under') {
  const left = align === 'start' ? button.left : button.right - menu.width;
  const under = button.bottom + GAP; const above = button.top - GAP - menu.height;
  const fitsUnder = under + menu.height <= room.height - EDGE; const fitsAbove = above >= EDGE;
  const top = (side === 'under' ? fitsUnder || !fitsAbove : fitsUnder && !fitsAbove) ? under : above;
  const inside = (at: number, size: number, most: number) => Math.max(EDGE, Math.min(at, most - EDGE - size));
  return { left: inside(left, menu.width, room.width), top: inside(top, menu.height, room.height) };
}

/** Puts an element in the browser's top layer: nothing can cut it off or be drawn over it. A test page has no such layer. */
function raise(element: HTMLElement | null) {
  if (!element || typeof element.showPopover !== 'function') return;
  element.popover = 'manual'; if (!element.matches(':popover-open')) element.showPopover();
}

/** The same for a window that is there as long as its component is. */
export function useTopLayer(ref: RefObject<HTMLElement | null>) {
  useLayoutEffect(() => raise(ref.current), [ref]);
}

/**
 * Opens a menu of a row in the browser's top layer, beside its button. There the scrolling list cannot cut it off and
 * nothing can be drawn over it. It closes when its button is scrolled out of the list.
 */
export function useMenuBeside({ open, onClose, menuRef, buttonRef, align = 'start', side = 'under', asWide = false }: {
  open: boolean; onClose: () => void; menuRef: RefObject<HTMLElement | null>; buttonRef: RefObject<HTMLElement | null>; align?: 'start' | 'end'; side?: 'under' | 'above'; asWide?: boolean;
}) {
  const close = useRef(onClose); useLayoutEffect(() => { close.current = onClose; });
  useLayoutEffect(() => {
    const menu = menuRef.current; const button = buttonRef.current; if (!open || !menu || !button) return undefined;
    raise(menu);
    const place = () => {
      const beside = button.getBoundingClientRect(); if (asWide) menu.style.width = `${beside.width}px`;
      const { left, top } = placeMenu(beside, { width: menu.offsetWidth, height: menu.offsetHeight }, { width: window.innerWidth, height: window.innerHeight }, align, side);
      menu.style.left = `${left}px`; menu.style.top = `${top}px`;
    };
    const scrolled = (event: Event) => {
      const list = event.target instanceof Element && event.target.contains(button) ? event.target.getBoundingClientRect() : null;
      const { top, bottom } = button.getBoundingClientRect(); if (list && (bottom <= list.top || top >= list.bottom)) close.current(); else place();
    };
    place();
    const resized = typeof ResizeObserver === 'undefined' ? null : new ResizeObserver(place); resized?.observe(menu);
    window.addEventListener('resize', place); document.addEventListener('scroll', scrolled, true);
    return () => { resized?.disconnect(); window.removeEventListener('resize', place); document.removeEventListener('scroll', scrolled, true); };
  }, [align, asWide, buttonRef, menuRef, open, side]);
}
