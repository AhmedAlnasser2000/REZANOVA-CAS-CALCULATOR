// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/**
 * What an open page still holds back: Graphing hands its state to the tab a moment after a change, so that moving a
 * graph does not write on every frame. Before a tab closes, and before the page is left, it hands that over at once.
 */
const pages = new Set<() => void>();

/** Asks the page for what it holds back when it is needed; returns the way to stop asking. */
export function onHandOver(handOver: () => void) {
  pages.add(handOver); return () => { pages.delete(handOver); };
}

export const handOverPendingWork = () => { for (const handOver of [...pages]) handOver(); };
