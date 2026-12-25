// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { GraphAxisNumberV3, GraphGridSceneV3 } from '../contracts';

// How strong each number of the axes is drawn (GRAPH-TRUTH1 T3). While zooming, a number's strength is the share of the
// zooms nearby at which it is shown. When the zoom stops, it settles to shown or not shown, so a picture at rest never
// depends on what came before. A number that comes or goes while the view only moves does so at once, at the edge.

/** From nothing to full strength, in milliseconds. */
const FADE = 150;
/** So long after its newest step a zoom counts as going on. */
const STILL = 90;
/** So long after a zoom a change of numbers still belongs to it. */
const AFTER = 400;

export type NumberStrength = { readonly number: GraphAxisNumberV3; readonly strength: number };

export class AxisNumberFade {
  private readonly held = new Map<string, { number: GraphAxisNumberV3; strength: number }>();
  private zoom = '';
  private zoomedAt = -Infinity;
  private lastAt = -Infinity;
  private mark: string | null = null;
  private kind: GraphGridSceneV3['kind'] | null = null;

  /** Forgets everything: the next numbers stand at once. */
  reset() { this.held.clear(); this.mark = null; this.zoom = ''; this.zoomedAt = -Infinity; }

  /**
   * The strengths at `time`. `busy` asks for another picture, because a number is not yet at rest.
   * With `calm` (the person asked for less motion) every number stands or goes at once.
   */
  next(scene: GraphGridSceneV3, time: number, calm: boolean): { numbers: NumberStrength[]; busy: boolean } {
    const first = this.mark === null;
    if (scene.zoom !== this.zoom) { if (!first) this.zoomedAt = time; this.zoom = scene.zoom; }
    const zooming = time - this.zoomedAt < STILL;
    // A zoom moments ago explains the change, and so does the pole of a polar grid that has just come into view or left
    // it. Otherwise the view only moved, and the change is at its edge; or the axes now count in something else.
    const turned = scene.kind === 'polar' && this.kind === 'polar' && scene.mark !== this.mark;
    const gradual = !first && !calm && (time - this.zoomedAt < AFTER || turned);
    const step = Math.max(0, Math.min(50, time - this.lastAt)) / FADE; this.lastAt = time; this.mark = scene.mark; this.kind = scene.kind;
    const now = new Map(scene.numbers.map((number) => [number.key, number])); let busy = zooming && !calm;
    for (const [key, number] of now) {
      const held = this.held.get(key); if (held) held.number = number; else this.held.set(key, { number, strength: gradual ? 0 : 1 });
    }
    for (const [key, held] of this.held) {
      const number = now.get(key);
      const goal = !number ? 0 : zooming && !calm && number.share !== undefined ? number.share : number.shown ? 1 : 0;
      // A number under way keeps its pace, also when the time for new changes is over.
      const moves = gradual || (!calm && held.strength > 0 && held.strength < 1);
      held.strength = moves ? held.strength + Math.max(-step, Math.min(step, goal - held.strength)) : goal;
      if (goal === 0 && held.strength <= 0) this.held.delete(key); else if (held.strength !== goal) busy = true;
    }
    return { numbers: [...this.held.values()].map(({ number, strength }) => ({ number, strength })), busy };
  }
}
