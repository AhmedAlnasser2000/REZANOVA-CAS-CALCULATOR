// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import { sliderGridDigits } from './slider-grid';
import { createSliderPlayTrack, sliderPlayPosition, SLIDER_SWEEP_MS, type SliderPlayStart } from './slider-play';

const play = (over: Partial<SliderPlayStart> = {}): SliderPlayStart => (
  { mode: 'back-and-forth', minimum: -3, maximum: 3, speed: 1, start: -3, direction: 1, ...over }
);
const digitsFor = (minimum: number, maximum: number) => sliderGridDigits(minimum, maximum, 300);

describe('slider play', () => {
  it('crosses the range once in the sweep time at speed 1, in proportion to the time', () => {
    expect(sliderPlayPosition(play(), 0).value).toBe(-3);
    // Five seconds for the whole range: halfway after 2.5 s.
    expect(SLIDER_SWEEP_MS).toBe(5000);
    expect(sliderPlayPosition(play(), 2500).value).toBeCloseTo(0, 12);
    expect(sliderPlayPosition(play(), SLIDER_SWEEP_MS / 2).value).toBeCloseTo(0, 12);
    expect(sliderPlayPosition(play(), SLIDER_SWEEP_MS / 4).value).toBeCloseTo(-1.5, 12);
    expect(sliderPlayPosition(play({ speed: 4 }), SLIDER_SWEEP_MS / 8).value).toBeCloseTo(0, 12);
    expect(sliderPlayPosition(play({ speed: 0.25 }), SLIDER_SWEEP_MS * 2).value).toBeCloseTo(0, 12);
  });

  it('turns at both ends when playing back and forth', () => {
    const up = sliderPlayPosition(play(), SLIDER_SWEEP_MS * 0.75);
    expect(up.value).toBeCloseTo(1.5, 12);
    expect(up.direction).toBe(1);
    const down = sliderPlayPosition(play(), SLIDER_SWEEP_MS * 1.25);
    expect(down.value).toBeCloseTo(1.5, 12);
    expect(down.direction).toBe(-1);
    const upAgain = sliderPlayPosition(play(), SLIDER_SWEEP_MS * 2.25);
    expect(upAgain.value).toBeCloseTo(-1.5, 12);
    expect(upAgain.direction).toBe(1);
    // The turn itself is at the maximum, and nothing leaves the range.
    expect(sliderPlayPosition(play(), SLIDER_SWEEP_MS).value).toBeCloseTo(3, 12);
    for (let time = 0; time < SLIDER_SWEEP_MS * 5; time += 137) {
      const { value } = sliderPlayPosition(play(), time);
      expect(value).toBeGreaterThanOrEqual(-3);
      expect(value).toBeLessThanOrEqual(3);
    }
  });

  it('starts from the value and in the direction it is given', () => {
    const downward = play({ start: 1, direction: -1 });
    expect(sliderPlayPosition(downward, 0)).toMatchObject({ value: 1, direction: -1 });
    expect(sliderPlayPosition(downward, SLIDER_SWEEP_MS / 6).value).toBeCloseTo(0, 12);
    // Past the minimum it comes back up.
    expect(sliderPlayPosition(downward, SLIDER_SWEEP_MS).value).toBeCloseTo(-1, 12);
    expect(sliderPlayPosition(downward, SLIDER_SWEEP_MS).direction).toBe(1);
  });

  it('jumps back to the minimum when repeating in one direction', () => {
    const repeat = play({ mode: 'repeat', start: 0 });
    expect(sliderPlayPosition(repeat, SLIDER_SWEEP_MS / 4).value).toBeCloseTo(1.5, 12);
    expect(sliderPlayPosition(repeat, SLIDER_SWEEP_MS * 0.75).value).toBeCloseTo(-1.5, 12);
    expect(sliderPlayPosition(repeat, SLIDER_SWEEP_MS * 1.75).value).toBeCloseTo(-1.5, 12);
    expect(sliderPlayPosition(repeat, SLIDER_SWEEP_MS * 0.75).direction).toBe(1);
  });

  it('stops at the maximum when playing once, and starts over from the minimum when pressed there', () => {
    const once = play({ mode: 'once', start: 0 });
    expect(sliderPlayPosition(once, SLIDER_SWEEP_MS / 4)).toMatchObject({ finished: false });
    expect(sliderPlayPosition(once, SLIDER_SWEEP_MS / 2)).toEqual({ value: 3, direction: 1, maximum: 3, finished: true });
    expect(sliderPlayPosition(once, SLIDER_SWEEP_MS * 9)).toMatchObject({ value: 3, finished: true });
    const atEnd = play({ mode: 'once', start: 3 });
    expect(sliderPlayPosition(atEnd, 0)).toMatchObject({ value: -3, finished: false });
    expect(sliderPlayPosition(atEnd, SLIDER_SWEEP_MS)).toMatchObject({ value: 3, finished: true });
  });

  it('carries the maximum along when playing indefinitely', () => {
    const forever = play({ mode: 'indefinitely', start: 0 });
    expect(sliderPlayPosition(forever, SLIDER_SWEEP_MS / 4)).toEqual({ value: 1.5, direction: 1, maximum: 3, finished: false });
    const beyond = sliderPlayPosition(forever, SLIDER_SWEEP_MS * 2);
    expect(beyond.value).toBeCloseTo(12, 12);
    expect(beyond.maximum).toBe(beyond.value);
    expect(beyond.finished).toBe(false);
  });

  it('stays put on an empty range', () => {
    expect(sliderPlayPosition(play({ minimum: 2, maximum: 2, start: 2 }), 1234)).toMatchObject({ value: 2, finished: false });
    expect(sliderPlayPosition(play({ mode: 'once', minimum: 2, maximum: 2, start: 2 }), 0).finished).toBe(true);
    expect(sliderPlayPosition(play({ mode: 'repeat', minimum: 2, maximum: 2, start: 2 }), 1234).value).toBe(2);
    expect(sliderPlayPosition(play({ mode: 'indefinitely', minimum: 2, maximum: 2, start: 2 }), 1234)).toMatchObject({ value: 2, maximum: 2 });
  });

  it('glides while playing and lands on the grid when paused', () => {
    const track = createSliderPlayTrack({ ...play(), digitsFor });
    const moving = track.at(1234.5);
    // -3 + 6 * 1234.5 / 5000: not a grid value.
    expect(moving.value).toBeCloseTo(-1.5186, 10);
    expect(track.land()).toEqual({ value: -1.52, maximum: 3, direction: 1 });
  });

  it('resumes from where it landed without a jump, in the direction it had', () => {
    const first = createSliderPlayTrack({ ...play(), digitsFor });
    first.at(SLIDER_SWEEP_MS * 1.3);
    const landed = first.land();
    expect(landed).toEqual({ value: 1.2, maximum: 3, direction: -1 });
    const second = createSliderPlayTrack({ ...play({ start: landed.value, direction: landed.direction }), digitsFor });
    expect(second.at(0).value).toBe(1.2);
    expect(second.at(100).value).toBeLessThan(1.2);
    expect(second.at(100).value).toBeCloseTo(1.2 - 6 * 100 / SLIDER_SWEEP_MS, 12);
  });

  it('shows only step values when the slider has a typed step', () => {
    const track = createSliderPlayTrack({ ...play({ minimum: 0, maximum: 10, start: 0 }), step: 1, digitsFor });
    const seen = new Set<number>();
    for (let time = 0; time <= SLIDER_SWEEP_MS; time += 50) seen.add(track.at(time).value);
    expect([...seen]).toEqual([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);
    track.at(SLIDER_SWEEP_MS * 0.26);
    expect(track.land().value).toBe(3);
  });

  it('rests in a grown range after playing indefinitely', () => {
    const track = createSliderPlayTrack({ ...play({ mode: 'indefinitely', minimum: 0, maximum: 10, start: 0 }), digitsFor });
    const moving = track.at(SLIDER_SWEEP_MS * 1.2345);
    expect(moving.value).toBeCloseTo(12.345, 10);
    expect(moving.maximum).toBe(moving.value);
    const landed = track.land();
    // 0 to 12.345 on 300 pixels: hundredths.
    expect(landed.value).toBe(12.35);
    expect(landed.maximum).toBe(12.35);
    // Inside the range nothing grows.
    const short = createSliderPlayTrack({ ...play({ mode: 'indefinitely', minimum: 0, maximum: 10, start: 0 }), digitsFor });
    short.at(SLIDER_SWEEP_MS * 0.5);
    expect(short.land()).toMatchObject({ value: 5, maximum: 10 });
  });

  it('steps past the old maximum when playing indefinitely with a typed step', () => {
    const track = createSliderPlayTrack({ ...play({ mode: 'indefinitely', minimum: 0, maximum: 10, start: 0 }), step: 2, digitsFor });
    expect(track.at(SLIDER_SWEEP_MS * 1.31).value).toBe(12);
    expect(track.land()).toMatchObject({ value: 12, maximum: 12 });
  });
});
