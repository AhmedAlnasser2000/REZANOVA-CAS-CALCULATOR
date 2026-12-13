// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import { createGraphPlayClock, type GraphPlayClockTrack } from './graph-play-clock';

function setup() {
  const frames: Array<() => void> = [];
  const drawn: Array<Record<string, number>> = [];
  const finished: string[] = [];
  let time = 1000;
  let changes = 0;
  const clock = createGraphPlayClock({
    requestFrame: (callback) => { frames.push(callback); },
    now: () => time,
    frame: (values) => { drawn.push(values); },
    finished: (symbol) => { finished.push(symbol); },
  });
  clock.subscribe(() => { changes += 1; });
  return {
    clock, drawn, finished,
    changes: () => changes,
    pendingFrames: () => frames.length,
    /** One display frame, `ms` after the one before. */
    frame: (ms = 16) => { time += ms; frames.splice(0).forEach((callback) => callback()); },
  };
}

/** A track whose value is its elapsed time, finished from `end` on. */
const elapsed = (end = Infinity): GraphPlayClockTrack => ({ at: (ms) => ({ value: ms, finished: ms >= end }) });

describe('graph play clock', () => {
  it('gives each playing slider the time that has passed since it started', () => {
    const t = setup();
    t.clock.start('a', elapsed());
    expect(t.clock.isPlaying('a')).toBe(true);
    expect(t.pendingFrames()).toBe(1);
    t.frame();
    // The first frame starts the time; nothing has passed yet.
    expect(t.drawn).toEqual([{ a: 0 }]);
    t.frame(16); t.frame(20);
    expect(t.drawn).toEqual([{ a: 0 }, { a: 16 }, { a: 36 }]);
    expect(t.pendingFrames()).toBe(1);
  });

  it('follows the time, not the number of frames', () => {
    const t = setup();
    t.clock.start('a', elapsed());
    t.frame();
    t.frame(250);
    expect(t.drawn.at(-1)).toEqual({ a: 250 });
  });

  it('plays several sliders on one clock, each with its own time', () => {
    const t = setup();
    t.clock.start('a', elapsed());
    t.frame(); t.frame(16);
    t.clock.start('b', elapsed());
    expect(t.pendingFrames()).toBe(1);
    t.frame(16);
    expect(t.drawn.at(-1)).toEqual({ a: 32, b: 16 });
    expect(t.clock.playing()).toEqual(['a', 'b']);
  });

  it('stops asking for frames when nothing plays, and starts again', () => {
    const t = setup();
    t.clock.start('a', elapsed());
    t.frame(); t.frame();
    t.clock.stop('a');
    expect(t.clock.isPlaying('a')).toBe(false);
    t.frame();
    expect(t.pendingFrames()).toBe(0);
    expect(t.drawn).toHaveLength(2);
    t.clock.start('a', elapsed());
    t.frame(500);
    // The pause in between is not counted.
    expect(t.drawn.at(-1)).toEqual({ a: 0 });
    t.frame(16);
    expect(t.drawn.at(-1)).toEqual({ a: 16 });
  });

  it('lets go of a slider whose track has finished, after drawing its last value', () => {
    const t = setup();
    t.clock.start('a', elapsed(30));
    t.frame(); t.frame(16);
    expect(t.finished).toEqual([]);
    t.frame(16);
    expect(t.drawn.at(-1)).toEqual({ a: 32 });
    expect(t.finished).toEqual(['a']);
    expect(t.clock.isPlaying('a')).toBe(false);
  });

  it('holds a slider the hand has taken: still playing, its time standing still', () => {
    const t = setup();
    t.clock.start('a', elapsed());
    t.clock.start('b', elapsed());
    t.frame(); t.frame(16);
    t.clock.hold('a');
    t.frame(16);
    expect(t.drawn.at(-1)).toEqual({ b: 32 });
    expect(t.clock.isPlaying('a')).toBe(true);
    // Released: it starts again on a new track.
    t.clock.start('a', elapsed());
    t.frame(16);
    expect(t.drawn.at(-1)).toEqual({ a: 16, b: 48 });
  });

  it('asks for no frames while every playing slider is held', () => {
    const t = setup();
    t.clock.start('a', elapsed());
    t.frame();
    t.clock.hold('a');
    t.frame();
    expect(t.pendingFrames()).toBe(0);
    t.clock.start('a', elapsed());
    expect(t.pendingFrames()).toBe(1);
  });

  it('does not count the time the page was hidden', () => {
    const t = setup();
    t.clock.start('a', elapsed());
    t.frame(); t.frame(16);
    t.clock.skipGap();
    t.frame(60_000);
    expect(t.drawn.at(-1)).toEqual({ a: 16 });
    t.frame(16);
    expect(t.drawn.at(-1)).toEqual({ a: 32 });
  });

  it('tells its listeners when the set of playing sliders changes, and only then', () => {
    const t = setup();
    t.clock.start('a', elapsed(20));
    expect(t.changes()).toBe(1);
    t.clock.start('a', elapsed(20));
    expect(t.changes()).toBe(1);
    t.frame(); t.frame(32);
    expect(t.changes()).toBe(2);
    t.clock.stop('a');
    expect(t.changes()).toBe(2);
    t.clock.start('b', elapsed());
    t.clock.stop('b');
    expect(t.changes()).toBe(4);
  });
});
