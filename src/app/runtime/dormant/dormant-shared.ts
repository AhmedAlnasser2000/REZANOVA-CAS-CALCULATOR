import { createRef, type RefObject } from 'react';

/**
 * Shared pieces of the dormant stand-ins (W0-PREP, user decision 2026-12-02).
 *
 * The locked workspaces ("Unavailable: being rebuilt") cannot be opened by any route, so AppMain no longer runs their
 * real runtime hooks at startup. Each stand-in returns the same shape as the real hook, typed against it with
 * `import type` (erased from the bundle), so the kept code still compiles and still matches. Values are the real
 * starting values; actions do nothing, and navigation returns to the launcher. When a workspace is rebuilt, its new
 * runtime replaces the stand-in.
 */

/** Ignores its arguments. Used for setters and actions of a workspace that cannot be opened. */
export function dormantNoop(...ignored: unknown[]): void {
  void ignored;
}

/** A ref that nothing attaches to while the workspace is locked. */
export function dormantRef<T>(): RefObject<T | null> {
  return createRef<T>();
}

