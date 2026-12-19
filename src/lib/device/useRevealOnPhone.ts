// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { useEffect, useRef, type RefObject } from 'react';
import { isPhone } from './phone';

/** A reveal this recent is still sliding into place when the run ends. */
const SETTLING_MS = 1500;

/**
 * On a phone, brings a run's result into view once, when it first appears (OFFLINE1 decision 20, E): the answer is
 * below the fold there, and a finished run otherwise looks as if nothing happened. One reveal per run, so a reader who
 * scrolls away while the answer is being checked is not pulled back.
 *
 * When the run ends, the "working" line above the result goes and the page shifts. If the reveal was a moment ago, or
 * the result has only slipped a little above the top, it is put back in place.
 */
export function useRevealOnPhone(target: RefObject<HTMLElement | null>, run: { readonly running: boolean; readonly shown: boolean }) {
  const before = useRef({ running: run.running, shown: run.shown, revealed: run.shown, at: 0 });
  useEffect(() => {
    const last = before.current;
    const started = run.running && !last.running;
    const ended = last.running && !run.running;
    const revealed = started ? false : last.revealed;
    const due = run.shown && !revealed && (!last.shown || started || ended);
    before.current = { running: run.running, shown: run.shown, revealed: revealed || due, at: due ? Date.now() : last.at };
    if (!isPhone()) return;
    const reveal = () => target.current?.scrollIntoView({ block: 'start', behavior: 'smooth' });
    if (due) reveal();
    else if (ended && run.shown && revealed) {
      const top = target.current?.getBoundingClientRect().top ?? 0;
      if (Date.now() - last.at < SETTLING_MS || (top < 0 && top > -160)) reveal();
    }
  }, [run.running, run.shown, target]);
}
