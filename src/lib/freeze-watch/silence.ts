// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/** How long the page may be silent before the user is told (owner's decision, 2026-12-30). */
export const FREEZE_LIMIT_MS = 8_000;
/** How often the page says that it answers. */
export const BEAT_MS = 1_000;
/** How often the watcher looks. */
export const LOOK_MS = 500;

/**
 * Counts how long a page has been silent, in looks of the watcher and not by the clock: a computer that slept for an
 * hour makes both sides miss the hour, and the page is not taken for frozen when it wakes.
 */
export class Silence {
  #looks: number | null = null;
  readonly #limit: number;

  constructor(limitMs = FREEZE_LIMIT_MS, lookMs = LOOK_MS) { this.#limit = Math.ceil(limitMs / lookMs); }

  /** The page answers. True when it was frozen until now. */
  beat(): boolean {
    const frozen = this.#looks !== null && this.#looks >= this.#limit;
    this.#looks = 0;
    return frozen;
  }

  /** The page is out of sight, where a browser slows it down on purpose: nobody waits for it. */
  rest(): void { this.#looks = null; }

  /** One look at the page. True once, when it has been silent too long. */
  look(): boolean {
    if (this.#looks === null) return false;
    this.#looks += 1;
    return this.#looks === this.#limit;
  }
}
