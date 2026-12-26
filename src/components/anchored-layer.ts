// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { useLayoutEffect, useRef, type RefObject } from 'react';
import { phoneLayout } from '../lib/device/phone-layout';

// Every menu, list and panel that a button opens stands at that button (APP-FRAME1; Notebook's layers did so first).

/** The room kept between an opened layer and the window's edge. */
const EDGE = 8;

type LayerAlign = 'start' | 'middle' | 'end';
type Box = { left: number; right: number; top: number; bottom: number };
type LayerPlace = { left: number; top: number; maxHeight: number; side: 'below' | 'above' | 'beside' };

/**
 * Where a layer opens: right under its button, or above it when the room below is too small and there is more above.
 * With `prefer: 'above'` it is the other way round. It never runs off the window; where the room is short it scrolls
 * inside `maxHeight`. A tall panel that may stand `beside` its button does that instead, when it fits there whole.
 */
export function placeAtButton({ align = 'start', beside = false, button, gap, layer, prefer = 'below', view }: {
  align?: LayerAlign;
  beside?: boolean;
  button: Box;
  gap: number;
  layer: { width: number; height: number };
  prefer?: 'below' | 'above';
  view: { width: number; height: number };
}): LayerPlace {
  const below = view.height - button.bottom - gap - EDGE;
  const above = button.top - gap - EDGE;
  if (beside && Math.max(below, above) < layer.height && layer.height <= view.height - 2 * EDGE && button.right + gap + layer.width <= view.width - EDGE) {
    return { side: 'beside', maxHeight: view.height - 2 * EDGE, left: button.right + gap, top: Math.max(EDGE, Math.min(button.top, view.height - layer.height - EDGE)) };
  }
  const [first, second] = prefer === 'below' ? [below, above] : [above, below];
  const side = (first >= layer.height || first >= second) === (prefer === 'below') ? 'below' : 'above';
  const maxHeight = Math.max(80, side === 'below' ? below : above);
  const wanted = align === 'end' ? button.right - layer.width : align === 'middle' ? (button.left + button.right - layer.width) / 2 : button.left;
  return {
    side,
    maxHeight,
    left: Math.max(EDGE, Math.min(wanted, view.width - layer.width - EDGE)),
    top: side === 'below' ? button.bottom + gap : Math.max(EDGE, button.top - gap - Math.min(layer.height, maxHeight)),
  };
}

/** Puts an element in the browser's top layer: nothing can cut it off or be drawn over it. A test page has no such layer. */
export function raiseLayer(element: HTMLElement | null) {
  if (!element || typeof element.showPopover !== 'function') return;
  element.popover = 'manual'; if (!element.matches(':popover-open')) element.showPopover();
}

/** How many layers are up from the bottom of a phone's screen. */
let sheets = 0;

/**
 * On an upright phone a menu comes up from the bottom of the screen, within the thumb's reach, and the page behind it is
 * dimmed and takes no taps (anchored.css). Returns what takes that back.
 */
function asSheet(layer: HTMLElement) {
  let pressed = false;
  const down = () => { pressed = true; }; const up = () => { pressed = false; };
  window.addEventListener('pointerdown', down, true); window.addEventListener('pointerup', up, true); window.addEventListener('pointercancel', up, true);
  layer.classList.add('is-sheet'); sheets += 1; document.documentElement.dataset.sheet = 'open';
  return () => {
    layer.classList.remove('is-sheet'); sheets -= 1;
    window.removeEventListener('pointerdown', down, true); window.removeEventListener('pointerup', up, true); window.removeEventListener('pointercancel', up, true);
    const wake = () => { if (sheets === 0) delete document.documentElement.dataset.sheet; };
    // The tap outside that closed it must press nothing behind it: its click comes just after the finger leaves.
    if (pressed) for (const end of ['pointerup', 'pointercancel']) window.addEventListener(end, () => window.setTimeout(wake, 30), { capture: true, once: true });
    else wake();
  };
}

type AnchorOptions = {
  align?: LayerAlign;
  /** The layer is as wide as its button. */
  asWide?: boolean;
  beside?: boolean;
  findButton: () => HTMLElement | null;
  gap?: number;
  layerRef: RefObject<HTMLElement | null>;
  /** The button has been scrolled out of the list it stands in. */
  onGone?: () => void;
  onPlace?: (layer: HTMLElement, button: HTMLElement, side: LayerPlace['side']) => void;
  /** For a layer whose component stays while the layer comes and goes. */
  open?: boolean;
  prefer?: 'below' | 'above';
  /** On an upright phone it comes up from the bottom instead (menus, lists and panels; not a tip or a card). */
  sheet?: boolean;
};

/**
 * Keeps an open layer at its button while the window, the page or either of the two changes. The layer is drawn hidden
 * until it has its place, so it never flashes elsewhere.
 */
export function useAnchoredLayer({ layerRef, open = true, ...options }: AnchorOptions) {
  const latest = useRef(options);
  useLayoutEffect(() => { latest.current = options; });

  useLayoutEffect(() => {
    if (!open) return undefined;
    let leaveSheet: (() => void) | null = null;
    const place = () => {
      const layer = layerRef.current; const now = latest.current; const button = now.findButton();
      if (!layer) return;
      if (now.sheet && phoneLayout() === 'upright') {
        leaveSheet ??= asSheet(layer);
        // The stylesheet places it.
        for (const name of ['left', 'top', 'width', 'max-height', 'min-width']) layer.style.removeProperty(name);
        layer.style.visibility = 'visible'; return;
      }
      leaveSheet?.(); leaveSheet = null;
      if (!button) return;
      // Its button left the page, as a list does that closes when the phone is turned.
      if (now.onGone && typeof button.checkVisibility === 'function' && !button.checkVisibility()) { now.onGone(); return; }
      if (now.asWide) layer.style.width = `${button.offsetWidth}px`;
      const { width, height } = layer.getBoundingClientRect();
      const at = placeAtButton({
        // The height it needs, also while a smaller window makes it scroll.
        align: now.align, beside: now.beside, prefer: now.prefer, button: button.getBoundingClientRect(), gap: now.gap ?? 4, layer: { width, height: Math.max(height, layer.scrollHeight + layer.offsetHeight - layer.clientHeight) },
        view: { width: document.documentElement.clientWidth || window.innerWidth, height: document.documentElement.clientHeight || window.innerHeight },
      });
      now.onPlace?.(layer, button, at.side);
      layer.style.left = `${at.left}px`; layer.style.top = `${at.top}px`; layer.style.maxHeight = `${at.maxHeight}px`;
      layer.style.visibility = 'visible';
    };
    /** The layer's own list scrolling moves nothing. */
    const onScroll = (event: Event) => {
      if (event.target instanceof Node && layerRef.current?.contains(event.target)) return;
      if (leaveSheet) return;
      const { findButton, onGone } = latest.current; const button = onGone ? findButton() : null;
      if (onGone && button && event.target instanceof Element && event.target.contains(button)) {
        const [at, list] = [button.getBoundingClientRect(), event.target.getBoundingClientRect()];
        if (at.bottom <= list.top || at.top >= list.bottom) { onGone(); return; }
      }
      place();
    };
    place();
    const watch = typeof ResizeObserver === 'undefined' ? null : new ResizeObserver(place);
    if (layerRef.current) watch?.observe(layerRef.current);
    const button = latest.current.findButton(); if (button) watch?.observe(button);
    window.addEventListener('resize', place); window.addEventListener('scroll', onScroll, true);
    window.visualViewport?.addEventListener('resize', place); window.visualViewport?.addEventListener('scroll', place);
    return () => {
      leaveSheet?.(); watch?.disconnect();
      window.removeEventListener('resize', place); window.removeEventListener('scroll', onScroll, true);
      window.visualViewport?.removeEventListener('resize', place); window.visualViewport?.removeEventListener('scroll', place);
    };
  }, [layerRef, open]);
}

/**
 * For a menu or panel drawn in place, inside a list or a bar that would cut it off: it opens in the browser's top layer,
 * at its button, and closes when that button is scrolled out of its list.
 */
export function useRaisedLayer({ layerRef, onClose, open = true, ...options }: Omit<AnchorOptions, 'onGone' | 'onPlace'> & { onClose: () => void }) {
  // Before the layer gets its place: raising it changes what it is measured against.
  useLayoutEffect(() => { if (open) raiseLayer(layerRef.current); }, [layerRef, open]);
  useAnchoredLayer({ ...options, layerRef, onGone: onClose, open });
}
