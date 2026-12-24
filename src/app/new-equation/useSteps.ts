// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { useEffect, useRef, useState } from 'react';
import { flushSync } from 'react-dom';

/** A step that took less than QUICK_MS lets the next one be twice as large; one above SLOW_MS makes it half as large. */
const QUICK_MS = 15, SLOW_MS = 30;
const FIRST_STEP = 4, LARGEST_STEP = 64;

/**
 * How many of `total` items to draw now: `first` of them at once and the others in small steps, so that the page
 * answers while a large answer is drawn (EQUATION-TIDY2 part 5). Each step is a task of its own, and the browser can
 * handle a click or a scroll between two of them. A step is sized by how long the one before it took. `identity` names
 * the list: with another one the count starts again.
 */
export function useSteps(total: number, first: number, identity: unknown): number {
  const [state, setState] = useState({ identity, count: first });
  const count = state.identity === identity ? state.count : first;
  if (state.identity !== identity) setState({ identity, count: first });
  const size = useRef(FIRST_STEP);
  useEffect(() => {
    if (count >= total) return undefined;
    const timer = setTimeout(() => {
      const start = performance.now();
      flushSync(() => setState({ identity, count: Math.min(total, count + size.current) }));
      const took = performance.now() - start;
      if (took < QUICK_MS) size.current = Math.min(LARGEST_STEP, size.current * 2);
      else if (took > SLOW_MS) size.current = Math.max(1, Math.floor(size.current / 2));
    });
    return () => clearTimeout(timer);
  }, [count, total, identity]);
  return Math.min(count, total);
}
