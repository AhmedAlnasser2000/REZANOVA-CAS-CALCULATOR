// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// The Graph controller samples one request at a time (GRAPHING-PERF1). What
// arrives meanwhile waits here. Since GRAPH-MOTION1 nothing waits on a timer:
// a saved change asks at once for its first picture (the settled quality: the
// quicker preview draws fast-oscillating curves wrongly) and for its polish.
// The newest input's first picture runs before its polish, a request the run
// in flight already covers is dropped, and a polish for an older input is
// stopped so it cannot hold back the new first picture; so is a first picture
// of an older document. A first picture for an older view or parameter value
// always finishes, so a run of view or value changes keeps drawing.

export type GraphSampleQuality = 'preview' | 'settled' | 'polish';
export type GraphQueuedSample<Snapshot> = {
  quality: GraphSampleQuality;
  snapshot: Snapshot;
  /** The sampled input: document, view and parameter revisions and the drawing size. */
  key: string;
  /** The document revision alone. */
  mathematicsKey: string;
};

const RANK: Record<GraphSampleQuality, number> = { preview: 0, settled: 1, polish: 2 };

/** The quality of the first picture of a saved change. Anything finer is a refinement of it. */
export const GRAPH_FIRST_PICTURE: GraphSampleQuality = 'settled';

export function graphSampleInputKeys(
  revisions: { mathematics: number; viewport: number; parameter: number },
  width: number,
  height: number,
) {
  const mathematicsKey = String(revisions.mathematics);
  return { mathematicsKey, key: `${mathematicsKey}:${revisions.parameter}:${revisions.viewport}:${Math.round(width)}x${Math.round(height)}` };
}

/** The waiting requests once `next` arrives while `inFlight` runs, and whether to stop `inFlight`. */
export function enqueueGraphSample<Snapshot>(
  queue: readonly GraphQueuedSample<Snapshot>[],
  inFlight: GraphQueuedSample<Snapshot>,
  next: GraphQueuedSample<Snapshot>,
): { queue: GraphQueuedSample<Snapshot>[]; supersede: boolean } {
  const refinement = RANK[inFlight.quality] > RANK[GRAPH_FIRST_PICTURE];
  const supersede = inFlight.key !== next.key && (refinement || inFlight.mathematicsKey !== next.mathematicsKey);
  // Already being drawn at the same or a better quality.
  if (inFlight.key === next.key && RANK[inFlight.quality] >= RANK[next.quality]) return { queue: [...queue], supersede: false };
  const waiting = queue.filter((entry) => entry.key === next.key && entry.quality !== next.quality);
  return { queue: [...waiting, next].sort((a, b) => RANK[a.quality] - RANK[b.quality]), supersede };
}
