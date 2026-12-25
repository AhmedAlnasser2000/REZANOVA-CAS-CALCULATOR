// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { useCallback, useEffect, useLayoutEffect, useRef, type RefObject } from 'react';
import type { AxisCover } from '../../lib/graphing';

/**
 * Where the chips and buttons that stand on the graph (`data-covers-graph`) lie, from the graph's upper left corner: the
 * numbers of the axes keep clear of them. They are measured when one comes, goes or changes its size, or the room it
 * stands in does, and not at every step of a move, because measuring makes the browser lay out the page at once.
 */
export function useCoveredParts(hostRef: RefObject<HTMLElement | null>, coveredRef: RefObject<readonly AxisCover[]>, onChange: () => void) {
  const parts = useRef<readonly Element[]>([]); const observer = useRef<ResizeObserver | null>(null);
  const measure = useCallback(() => {
    const host = hostRef.current; if (!host) return;
    const own = host.getBoundingClientRect(); if (own.width === 0) return;
    const now = parts.current.map((part) => {
      const { left, top, right, bottom } = part.getBoundingClientRect();
      return { left: left - own.left, top: top - own.top, right: right - own.left, bottom: bottom - own.top };
    }).filter((box) => box.right > box.left && box.right > 0 && box.bottom > 0 && box.left < own.width && box.top < own.height);
    if (JSON.stringify(now) === JSON.stringify(coveredRef.current)) return;
    coveredRef.current = now; onChange();
  }, [coveredRef, hostRef, onChange]);
  useLayoutEffect(() => {
    const host = hostRef.current; if (!host) return;
    const now = [...(host.closest('.graph-viewport-panel') ?? host).querySelectorAll('[data-covers-graph]')];
    if (now.length === parts.current.length && now.every((part, index) => part === parts.current[index])) return;
    parts.current = now; measure(); if (typeof ResizeObserver === 'undefined') return;
    observer.current?.disconnect(); observer.current = new ResizeObserver(measure);
    for (const part of new Set([host, ...now, ...now.flatMap(({ parentElement }) => parentElement ?? [])])) observer.current.observe(part);
  });
  useEffect(() => () => { observer.current?.disconnect(); observer.current = null; parts.current = []; }, []);
}
