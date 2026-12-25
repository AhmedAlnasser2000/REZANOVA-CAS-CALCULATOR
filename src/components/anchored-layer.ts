// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { useLayoutEffect, useRef, type RefObject } from 'react';

// Every menu, list and panel that a button opens stands at that button (APP-FRAME1; Notebook's layers did so first).

/** The room kept between an opened layer and the window's edge. */
const EDGE = 8;

type LayerAlign = 'start' | 'middle' | 'end';
type Box = { left: number; right: number; top: number; bottom: number };
type LayerPlace = { left: number; top: number; maxHeight: number; side: 'below' | 'above' };

/**
 * Where a layer opens: right under its button, or above it when the room below is too small and there is more above.
 * It never runs off the window; where the room is short it scrolls inside `maxHeight`.
 */
export function placeAtButton({ align = 'start', button, gap, layer, view }: {
  align?: LayerAlign;
  button: Box;
  gap: number;
  layer: { width: number; height: number };
  view: { width: number; height: number };
}): LayerPlace {
  const below = view.height - button.bottom - gap - EDGE;
  const above = button.top - gap - EDGE;
  const side = below >= layer.height || below >= above ? 'below' : 'above';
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

/**
 * Keeps an open layer at its button while the window, the page or either of the two changes. The layer is drawn hidden
 * until it has its place, so it never flashes elsewhere.
 */
export function useAnchoredLayer({ align, findButton, gap = 4, layerRef, onPlace }: {
  align?: LayerAlign;
  findButton: () => HTMLElement | null;
  gap?: number;
  layerRef: RefObject<HTMLElement | null>;
  onPlace?: (layer: HTMLElement, button: HTMLElement, side: LayerPlace['side']) => void;
}) {
  const latest = useRef({ align, findButton, gap, onPlace });
  useLayoutEffect(() => { latest.current = { align, findButton, gap, onPlace }; });

  useLayoutEffect(() => {
    const place = () => {
      const layer = layerRef.current; const now = latest.current; const button = now.findButton();
      if (!layer || !button) return;
      const { width, height } = layer.getBoundingClientRect();
      const at = placeAtButton({
        // The height it needs, also while a smaller window makes it scroll.
        align: now.align, button: button.getBoundingClientRect(), gap: now.gap, layer: { width, height: Math.max(height, layer.scrollHeight + layer.offsetHeight - layer.clientHeight) },
        view: { width: document.documentElement.clientWidth || window.innerWidth, height: document.documentElement.clientHeight || window.innerHeight },
      });
      now.onPlace?.(layer, button, at.side);
      layer.style.left = `${at.left}px`; layer.style.top = `${at.top}px`; layer.style.maxHeight = `${at.maxHeight}px`;
      layer.style.visibility = 'visible';
    };
    /** The layer's own list scrolling moves nothing. */
    const onScroll = (event: Event) => { if (!(event.target instanceof Node && layerRef.current?.contains(event.target))) place(); };
    place();
    const watch = typeof ResizeObserver === 'undefined' ? null : new ResizeObserver(place);
    if (layerRef.current) watch?.observe(layerRef.current);
    const button = latest.current.findButton(); if (button) watch?.observe(button);
    window.addEventListener('resize', place); window.addEventListener('scroll', onScroll, true);
    window.visualViewport?.addEventListener('resize', place); window.visualViewport?.addEventListener('scroll', place);
    return () => {
      watch?.disconnect();
      window.removeEventListener('resize', place); window.removeEventListener('scroll', onScroll, true);
      window.visualViewport?.removeEventListener('resize', place); window.visualViewport?.removeEventListener('scroll', place);
    };
  }, [layerRef]);
}
