// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { useCallback, useEffect, useRef, useState } from 'react';
import type { GraphDocumentV4 } from '../../lib/graphing';
import type { GraphWorkspaceSessionStateV7 } from './graph-workspace-session';

const NOTICE_MS = 6_000;

export type GraphViewAutoSwitch = {
  from: 'real' | 'complex';
  to: 'real' | 'complex';
  reason: 'complex-mapping-added' | 'complex-mapping-removed';
};

/** Items drawn in the complex plane: z-maps, loci such as |z-1| = 2, and root points. */
const COMPLEX_PLANE_KINDS = new Set(['complex-mapping', 'complex-locus', 'complex-roots']);

function complexMappingIds(document: GraphDocumentV4) {
  return new Set(document.items.flatMap((item) => (
    item.kind === 'relation' && COMPLEX_PLANE_KINDS.has(item.relation.kind) ? [item.itemId] : [])));
}

/**
 * The view follows complex-plane items (z-maps, loci, roots) only: a newly
 * authored one opens the Complex pane from Real, and removing the last one
 * returns to Real only when Complex was opened automatically. Trajectories
 * f(t) draw in the Real pane and never switch. A user's explicit mode choice
 * is never overridden for an item that already existed.
 */
export function graphViewAutoSwitch({ previous, next, mode, autoSwitched }: {
  previous: GraphDocumentV4;
  next: GraphDocumentV4;
  mode: 'real' | 'complex' | 'both';
  autoSwitched: boolean;
}): GraphViewAutoSwitch | null {
  const before = complexMappingIds(previous);
  const after = complexMappingIds(next);
  if (mode === 'real' && [...after].some((itemId) => !before.has(itemId))) {
    return { from: 'real', to: 'complex', reason: 'complex-mapping-added' };
  }
  if (mode === 'complex' && autoSwitched && before.size > 0 && after.size === 0) {
    return { from: 'complex', to: 'real', reason: 'complex-mapping-removed' };
  }
  return null;
}

function viewPolicyFor(mode: 'real' | 'complex'): GraphWorkspaceSessionStateV7['surface']['viewPolicy'] {
  return mode === 'real' ? { mode: 'real' } : { mode: 'complex', interpretation: 'complex-mapping' };
}

/** How long typing rests before the view follows a formula that is not finished. */
const TYPING_REST_MS = 500;

/**
 * Session-local auto-switch state. Whether Complex was opened automatically
 * is not persisted: after a reload the user's mode stands as chosen.
 *
 * While a formula is typed the view waits, because half of it can mean something else: `z=sin(x)` passes through `z`
 * and `z=si`, which are complex. In 3D it waits until the row is finished (Enter, or leaving it); in 2D until typing rests.
 */
export function useGraphViewAutoSwitch({ commit, read }: {
  commit: (session: GraphWorkspaceSessionStateV7) => void;
  read: () => GraphWorkspaceSessionStateV7;
}) {
  const autoSwitchedRef = useRef(false);
  /** The document before the formula that is being typed; null while nothing waits. */
  const beforeTyping = useRef<GraphDocumentV4 | null>(null);
  const rest = useRef<ReturnType<typeof setTimeout> | null>(null);
  const [notice, setNotice] = useState<GraphViewAutoSwitch | null>(null);
  useEffect(() => {
    if (!notice) return undefined;
    const timer = setTimeout(() => setNotice(null), NOTICE_MS);
    return () => clearTimeout(timer);
  }, [notice]);
  const stopWaiting = useCallback(() => {
    if (rest.current) clearTimeout(rest.current);
    rest.current = null; beforeTyping.current = null;
  }, []);
  useEffect(() => stopWaiting, [stopWaiting]);
  /** Applies the switch rule at once to a document change about to be committed. */
  const applyAutoView = useCallback((current: GraphWorkspaceSessionStateV7, next: GraphWorkspaceSessionStateV7) => {
    const previous = beforeTyping.current ?? current.document; stopWaiting();
    const change = graphViewAutoSwitch({ previous, next: next.document,
      mode: next.surface.viewPolicy.mode, autoSwitched: autoSwitchedRef.current });
    if (!change) return next;
    autoSwitchedRef.current = change.to === 'complex';
    setNotice(change);
    return { ...next, surface: { ...next.surface, viewPolicy: viewPolicyFor(change.to) } };
  }, [stopWaiting]);
  /** The formula is finished, or typing rests: the view follows it now. */
  const finishAutoView = useCallback(() => {
    if (!beforeTyping.current) return;
    const current = read(); const next = applyAutoView(current, current); if (next !== current) commit(next);
  }, [applyAutoView, commit, read]);
  /** A key was typed in a formula of `current`. */
  const waitWithAutoView = useCallback(({ document, surface }: GraphWorkspaceSessionStateV7) => {
    beforeTyping.current ??= document;
    if (rest.current) clearTimeout(rest.current);
    rest.current = surface.viewPolicy.mode === 'real' && surface.panes.real.dimension === '3d' ? null : setTimeout(finishAutoView, TYPING_REST_MS);
  }, [finishAutoView]);
  /** An explicit user choice ends automatic switching for the current mappings. */
  const markManualView = useCallback(() => { autoSwitchedRef.current = false; stopWaiting(); setNotice(null); }, [stopWaiting]);
  const dismissAutoView = useCallback(() => setNotice(null), []);
  return { applyAutoView, autoViewNotice: notice, dismissAutoView, finishAutoView, markManualView, waitWithAutoView };
}
