// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { GraphCameraStateV1 } from '../../../lib/graphing';

const same = (left: GraphCameraStateV1, right: GraphCameraStateV1) => left === right || JSON.stringify(left) === JSON.stringify(right);

/**
 * Tells a view that this page saved, and that now comes back with the graph, from one that was chosen elsewhere: a loaded
 * graph, an undo. On a slow device several saved views can be on their way at once. Taking the first one for a new view
 * would turn the graph back and stop what the person is doing (GRAPH3D-FIX1).
 */
export class SavedViews {
  private seen: GraphCameraStateV1;
  private onTheirWay: GraphCameraStateV1[] = [];

  constructor(first: GraphCameraStateV1) { this.seen = first; }

  send(camera: GraphCameraStateV1) { this.onTheirWay.push(camera); return camera; }

  /** Whether the graph's saved view is one that this page does not know. */
  isNews(camera: GraphCameraStateV1) {
    if (same(camera, this.seen)) return false;
    // The page may skip some of them, but it keeps their order.
    const at = this.onTheirWay.findIndex((sent) => same(sent, camera)); this.seen = camera; this.onTheirWay = at < 0 ? [] : this.onTheirWay.slice(at + 1);
    return at < 0;
  }
}
