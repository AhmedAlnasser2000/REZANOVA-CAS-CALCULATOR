// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// The play clock: one clock for every playing slider of a page. On each display frame it adds the time
// since the last frame to each slider's own elapsed time and asks its track where the slider is now.
// No timers: it runs on display frames and reads the time, so a late frame moves the sliders further.

export type GraphPlayClockTrack = {
  at(elapsedMs: number): { value: number; finished: boolean };
};

export type GraphPlayClockHost = {
  requestFrame(callback: () => void): void;
  /** Milliseconds, monotonic. */
  now(): number;
  /** The values of the playing sliders for this display frame. */
  frame(values: Record<string, number>): void;
  /** A slider's track has finished (play once reached its end); the clock has already let go of it. */
  finished(symbol: string): void;
};

export type GraphPlayClock = {
  /** Starts a slider, or gives a playing slider a new track; its elapsed time starts at zero. */
  start(symbol: string, track: GraphPlayClockTrack): void;
  /** The hand has the slider: it stays playing, but its time stands still until it is started again. */
  hold(symbol: string): void;
  stop(symbol: string): void;
  isPlaying(symbol: string): boolean;
  playing(): string[];
  /** The time until the next frame does not count (the page was hidden and no frames were drawn). */
  skipGap(): void;
  /** Called when the set of playing sliders changes. */
  subscribe(listener: () => void): () => void;
};

export function createGraphPlayClock(host: GraphPlayClockHost): GraphPlayClock {
  const entries = new Map<string, { track: GraphPlayClockTrack; elapsed: number; held: boolean }>();
  const listeners = new Set<() => void>();
  let ticking = false;
  let last: number | null = null;
  const notify = () => listeners.forEach((listener) => listener());
  const moving = () => [...entries.values()].some((entry) => !entry.held);

  const tick = () => {
    if (!moving()) { ticking = false; last = null; return; }
    const now = host.now();
    const passed = last === null ? 0 : Math.max(0, now - last);
    last = now;
    const values: Record<string, number> = {};
    const done: string[] = [];
    for (const [symbol, entry] of entries) {
      if (entry.held) continue;
      entry.elapsed += passed;
      const position = entry.track.at(entry.elapsed);
      values[symbol] = position.value;
      if (position.finished) done.push(symbol);
    }
    host.frame(values);
    if (done.length > 0) {
      done.forEach((symbol) => entries.delete(symbol));
      notify();
      done.forEach((symbol) => host.finished(symbol));
    }
    host.requestFrame(tick);
  };

  return {
    start(symbol, track) {
      const known = entries.has(symbol);
      entries.set(symbol, { track, elapsed: 0, held: false });
      if (!known) notify();
      if (ticking) return;
      // `last` is empty whenever the clock is not running, so the wait for this first frame is not counted.
      ticking = true;
      host.requestFrame(tick);
    },
    hold(symbol) {
      const entry = entries.get(symbol);
      if (entry) entry.held = true;
    },
    stop(symbol) {
      if (entries.delete(symbol)) notify();
    },
    isPlaying: (symbol) => entries.has(symbol),
    playing: () => [...entries.keys()],
    skipGap() { last = null; },
    subscribe(listener) {
      listeners.add(listener);
      return () => { listeners.delete(listener); };
    },
  };
}
