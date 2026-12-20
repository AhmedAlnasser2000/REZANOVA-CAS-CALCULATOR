// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/**
 * The Graph controller's sample results: the newest one, and the older ones whose buffers are released once no
 * render draws them. The newest is set only by `replace`, never from a render, so a render's effect that runs
 * after a newer result arrived cannot set an older one back (which once queued a result for release twice:
 * GUIDE8). Each result is released at most once.
 */
export type GraphSampleResults<T> = {
  /** The newest result (what the next render draws); a method, as React reads a `current` property as a ref. */
  newest(): T | null;
  /** A newer result, or none: the one it replaces is retired. */
  replace(next: T | null): void;
  /** After a render drew `drawn`: every retired result but that one is released. */
  settle(drawn: T | null): void;
  /** The graph closed: every result is released. */
  dispose(): void;
};

export function createGraphSampleResults<T extends object>(release: (result: T) => void): GraphSampleResults<T> {
  let current: T | null = null;
  const retired = new Set<T>();
  const free = (result: T) => { retired.delete(result); release(result); };
  return {
    newest: () => current,
    replace(next) {
      if (current && current !== next) retired.add(current);
      current = next;
      if (next) retired.delete(next);
    },
    settle(drawn) {
      [...retired].filter((result) => result !== drawn).forEach(free);
    },
    dispose() {
      [...retired].forEach(free);
      if (current) free(current);
      current = null;
    },
  };
}
