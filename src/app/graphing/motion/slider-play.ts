// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// Play: where a slider is after some time of playing. The value is a function of elapsed time, never of
// how many frames were drawn, so a slow frame moves the slider further instead of slowing the sweep.

import { snapSliderValue } from './slider-grid';

export type SliderPlayMode = 'back-and-forth' | 'repeat' | 'once' | 'indefinitely';

export const SLIDER_PLAY_MODES: readonly SliderPlayMode[] = ['back-and-forth', 'repeat', 'once', 'indefinitely'];
export const SLIDER_PLAY_SPEEDS: readonly number[] = [0.25, 0.5, 1, 2, 4];
export const DEFAULT_SLIDER_PLAY: { mode: SliderPlayMode; speed: number } = { mode: 'back-and-forth', speed: 1 };

/** A speed as it is shown: ¼×, ½×, 1×, 2×, 4×. */
export function sliderSpeedLabel(speed: number) {
  return `${speed === 0.25 ? '¼' : speed === 0.5 ? '½' : String(Number(speed.toFixed(2)))}×`;
}

/** At speed 1 the slider crosses its range once in this time. */
export const SLIDER_SWEEP_MS = 5000;

export type SliderPlayStart = {
  mode: SliderPlayMode;
  minimum: number;
  maximum: number;
  speed: number;
  /** The value when Play was pressed. */
  start: number;
  /** The direction when Play was pressed; only back and forth ever runs downward. */
  direction: 1 | -1;
};

export type SliderPlayPosition = {
  value: number;
  direction: 1 | -1;
  /** The slider's maximum now: play indefinitely carries it along with the value. */
  maximum: number;
  /** Play once has reached the maximum. */
  finished: boolean;
};

/** The exact (unsnapped) position after `elapsedMs` of playing. */
export function sliderPlayPosition(play: SliderPlayStart, elapsedMs: number): SliderPlayPosition {
  const { minimum, maximum, mode } = play;
  const span = maximum - minimum;
  if (!(span > 0)) return { value: minimum, direction: 1, maximum, finished: mode === 'once' };
  const travelled = span * play.speed * Math.max(0, elapsedMs) / SLIDER_SWEEP_MS;
  // Every leg is measured from the value Play started on, so that no time passed gives exactly that value.
  const base = Math.min(maximum, Math.max(minimum, play.start));
  if (mode === 'indefinitely') {
    const value = base + travelled;
    return { value, direction: 1, maximum: Math.max(maximum, value), finished: false };
  }
  if (mode === 'once') {
    // Pressed at the maximum, play once starts again from the minimum.
    const value = (base >= maximum ? minimum : base) + travelled;
    return { value: Math.min(maximum, value), direction: 1, maximum, finished: value >= maximum };
  }
  if (mode === 'repeat') {
    const room = maximum - base;
    return { value: travelled < room ? base + travelled : minimum + (travelled - room) % span, direction: 1, maximum, finished: false };
  }
  // Back and forth: the first leg runs to the end ahead; after it one cycle is down the range and up again
  // (or up and down, when Play started downward).
  const upward = play.direction > 0;
  const room = upward ? maximum - base : base - minimum;
  if (travelled <= room) return { value: upward ? base + travelled : base - travelled, direction: play.direction, maximum, finished: false };
  const along = (travelled - room) % (2 * span);
  const awayFromFirstEnd = along < span ? along : 2 * span - along;
  const returning = along >= span;
  return upward
    ? { value: maximum - awayFromFirstEnd, direction: returning ? 1 : -1, maximum, finished: false }
    : { value: minimum + awayFromFirstEnd, direction: returning ? -1 : 1, maximum, finished: false };
}

export type SliderPlayTrack = {
  /** What the slider shows after `elapsedMs`: gliding, or on a step value when the slider has a typed step. */
  at(elapsedMs: number): { value: number; maximum: number; finished: boolean };
  /**
   * Where the slider comes to rest when paused now: on its grid (or step), so that its readout is exactly
   * its value. `maximum` is the range it rests in.
   */
  land(): { value: number; maximum: number; direction: 1 | -1 };
};

/**
 * One run of Play, from the press to the pause. `digitsFor` gives the decimal grid of a range (it depends on
 * the track's width), `step` the typed step if any.
 */
export function createSliderPlayTrack(play: SliderPlayStart & {
  step?: number;
  digitsFor: (minimum: number, maximum: number) => number;
}): SliderPlayTrack {
  let last = sliderPlayPosition(play, 0);
  const grid = (maximum: number) => ({
    minimum: play.minimum, maximum, digits: play.digitsFor(play.minimum, maximum),
    ...(play.step === undefined ? {} : { step: play.step }),
  });
  return {
    at(elapsedMs) {
      last = sliderPlayPosition(play, elapsedMs);
      // A typed step leaves only its values, also while playing; a continuous slider glides.
      const value = play.step === undefined ? last.value : snapSliderValue(last.value, grid(last.maximum));
      return { value, maximum: last.maximum, finished: last.finished };
    },
    land() {
      const resting = grid(last.maximum);
      // Play indefinitely leaves the range ending where the slider rests; the nearest grid value may lie
      // one grid unit past the gliding value.
      const growing = play.mode === 'indefinitely' && play.step === undefined;
      const value = snapSliderValue(last.value, growing
        ? { ...resting, maximum: last.maximum + Number(`1e${-resting.digits}`) } : resting);
      return { value, maximum: Math.max(play.maximum, value), direction: last.direction };
    },
  };
}
