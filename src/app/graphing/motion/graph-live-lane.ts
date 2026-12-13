// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// The live lane: how a moving value (a dragged or playing slider) reaches the picture without going
// through the saved document. No timers and no React.
//
// - The newest values are published once per display frame (GPU-drawn graphs redraw from them at once).
// - Sampled curves: one job in flight; every finished picture is drawn; then the newest values are
//   sampled, and values in between are skipped.
// - A moving value is sampled at the settled quality, not the quicker preview: the preview draws a
//   fast-oscillating curve wrongly (y = sin(10ax) as a zigzag of 81 points), and a moving curve must not
//   be a wrong picture. A heavy curve therefore moves in fewer, correct pictures.
// - When the newest values have been drawn and a whole display frame passes with nothing newer, the same
//   values are refined to the polish quality; a newer value stops the refinement. A hand held still gets
//   the finished picture, and a hand that moves on every frame never pays for refinements it would not see.
// - The motion rests when the caller says so: the pointer or a key is released, Play is paused or ends.
//   Only then are the values committed to the document. A finished refinement is not a rest: a fast
//   sampler finishes inside one display frame, and resting there would save on every frame of a drag.

export type GraphLiveValues = Readonly<Record<string, number>>;
export type GraphLiveQuality = 'settled' | 'polish';

export type GraphLiveLaneHost<Picture> = {
  /** The picture for these values; null when the job was stopped, refused or failed. */
  sample(values: GraphLiveValues, quality: GraphLiveQuality): Promise<Picture | null>;
  /** Stops a refinement in flight, cooperatively. */
  stopRefinement(): void;
  /** Shows a live picture; null removes it. */
  draw(picture: Picture | null): void;
  /** The motion rests on these values: save them. */
  commit(values: GraphLiveValues): void;
  /**
   * The newest values are drawn (or could not be) and a whole display frame has passed with nothing newer:
   * the hand is still. A motion with no release of its own, a wheel zoom, rests here; the lane then does not
   * refine (what follows the rest draws the finished picture). Called before any refinement.
   */
  still?(): void;
  requestFrame(callback: () => void): void;
};

export type GraphLiveLane = {
  /** The newest value of one symbol. */
  set(symbol: string, value: number): void;
  /**
   * Publishes and samples the values set so far in this display frame, without waiting for the lane's own
   * frame. For a caller that already runs once per frame (the play clock): its values are drawn in the frame
   * in which it computed them.
   */
  flush(): void;
  /** A definite end of the motion: commit the newest values now. */
  rest(): void;
  /** The document now holds the committed values; nothing is held any longer. */
  release(): void;
  /** The values to draw with in place of the document's: live ones, or those committed but not yet in the document. */
  values(): GraphLiveValues | null;
  isLive(): boolean;
  /** While blocked the lane samples nothing (saved work or a pan has the worker); it keeps the newest values. */
  setBlocked(blocked: boolean): void;
  /** Removes the live picture once the saved picture has replaced it; ignored while live. */
  clearPicture(): void;
  /** Called once per display frame in which the values changed, at rest with the committed values, and with null on release. */
  subscribe(listener: (values: GraphLiveValues | null) => void): () => void;
  /** Drops the motion without committing it (the page is closing). The lane can be used again. */
  reset(): void;
};

const MOVING: GraphLiveQuality = 'settled';
const REFINEMENTS = ['polish'] as const;

export function createGraphLiveLane<Picture>(host: GraphLiveLaneHost<Picture>): GraphLiveLane {
  let live: GraphLiveValues | null = null;
  let held: GraphLiveValues | null = null;
  /** The newest published values not yet sampled. */
  let wanted: GraphLiveValues | null = null;
  let frameDue = false;
  /** Values were set that have not been published yet. */
  let dirty = false;
  let running = false;
  let refining = false;
  let blocked = false;
  /** Raised at every rest: results of jobs started before it are dropped. */
  let generation = 0;
  const listeners = new Set<(values: GraphLiveValues | null) => void>();
  const publish = (values: GraphLiveValues | null) => listeners.forEach((listener) => listener(values));

  const sample = async (values: GraphLiveValues, quality: GraphLiveQuality) => {
    try { return await host.sample(values, quality); } catch { return null; }
  };

  const finish = () => {
    if (!live) return;
    const values = live;
    live = null; wanted = null; dirty = false; held = values; generation += 1;
    if (refining) host.stopRefinement();
    publish(values);
    host.commit(values);
  };

  const pump = async () => {
    if (running) return;
    running = true;
    try {
      while (wanted && !blocked) {
        const mine = generation;
        const values = wanted;
        wanted = null;
        const moving = await sample(values, MOVING);
        if (mine !== generation) continue;
        if (moving !== null) host.draw(moving);
        // A newer value is already here: no refinement, and no waiting either.
        if (wanted || dirty) continue;
        // The display frame is the lane's unit of time: nothing newer by the next frame means the hand rests.
        await new Promise<void>((resolve) => { host.requestFrame(resolve); });
        if (mine !== generation) continue;
        if (!wanted && !dirty && !blocked) host.still?.();
        // The host rested the motion there: nothing more for these values.
        if (mine !== generation) continue;
        // A picture that could not be sampled is not refined.
        for (const quality of moving === null ? [] : REFINEMENTS) {
          if (wanted || dirty || blocked) break;
          refining = true;
          const refined = await sample(values, quality);
          refining = false;
          if (mine !== generation || refined === null) break;
          host.draw(refined);
        }
      }
    } finally {
      running = false;
    }
  };

  const publishNewest = () => {
    if (!live || !dirty) return;
    dirty = false;
    publish(live);
    wanted = live;
    void pump();
  };
  const onFrame = () => {
    frameDue = false;
    publishNewest();
  };

  return {
    set(symbol, value) {
      if (live && live[symbol] === value) return;
      live = { ...(live ?? held ?? {}), [symbol]: value };
      held = null;
      dirty = true;
      if (refining) host.stopRefinement();
      if (frameDue) return;
      frameDue = true;
      host.requestFrame(onFrame);
    },
    flush: publishNewest,
    rest: finish,
    release() {
      if (!held) return;
      held = null;
      publish(null);
    },
    values: () => live ?? held,
    isLive: () => live !== null,
    setBlocked(next) {
      blocked = next;
      if (!next) void pump();
    },
    clearPicture() { if (!live) host.draw(null); },
    subscribe(listener) {
      listeners.add(listener);
      return () => { listeners.delete(listener); };
    },
    reset() {
      generation += 1;
      if (refining) host.stopRefinement();
      live = null; held = null; wanted = null; dirty = false;
    },
  };
}
