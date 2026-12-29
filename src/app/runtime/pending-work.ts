// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/**
 * What an open page still holds back: Graphing hands its state to the tab a moment after a change, so that moving a
 * graph does not write on every frame, and Notebook saves a moment after the last key. Before a tab closes, and before
 * the page is left, it hands that over at once.
 */
type HandOver = () => unknown;
const pages = new Set<HandOver>(); const parts = new Set<HandOver>();

const joining = (group: Set<HandOver>) => (handOver: HandOver) => { group.add(handOver); return () => { group.delete(handOver); }; };
/** Asks the page for what it holds back when it is needed; returns the way to stop asking. */
export const onHandOver = joining(pages);
/** The same for a part of a page, which hands over to its page: it is asked first. */
export const onPartHandOver = joining(parts);

/** Every page is asked before this returns; the promise ends when what they still had to save is saved, or failed to be. */
export const handOverPendingWork = (): Promise<unknown> => Promise.allSettled([...parts, ...pages].map((handOver) => handOver()));
