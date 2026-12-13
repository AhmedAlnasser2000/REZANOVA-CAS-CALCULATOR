// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import assert from 'node:assert/strict';
import { describe, it } from 'node:test';
import {
  aggregateRuns, changedFrameTimes, levelFromPixel, markdownTable, pictureTimes, probeDelays, quantile, summarizeAfterInput, summarizeFrames,
  summarizeMotionWaits, summarizePictures, summarizeValueChanges,
} from './summary.mjs';

describe('graph bench summaries', () => {
  it('times the first and the last screen change after one input, ignoring what came before it', () => {
    assert.deepEqual(summarizeAfterInput([900, 1040, 1010, 1500], 1000), { firstMs: 10, lastMs: 500 });
    // A change at the very moment of the input counts; one just before it does not.
    assert.deepEqual(summarizeAfterInput([999.9, 1000], 1000), { firstMs: 0, lastMs: 0 });
    assert.deepEqual(summarizeAfterInput([100, 200], 1000), { firstMs: null, lastMs: null });
    assert.deepEqual(summarizeAfterInput([], 1000), { firstMs: null, lastMs: null });
  });

  it('takes quantiles by interpolation and ignores non-numbers', () => {
    assert.equal(quantile([4, 1, 3, 2], 0.5), 2.5);
    assert.equal(quantile([10, 20, 30], 0.5), 20);
    assert.equal(quantile([10, 20, 30, Number.NaN], 1), 30);
    assert.equal(quantile([], 0.5), null);
  });

  it('summarises animation-frame intervals', () => {
    assert.deepEqual(summarizeFrames([0, 16, 32, 82]), { frameCount: 3, avgFrameMs: 27.33, p95FrameMs: 50, longFrames: 1 });
    assert.equal(summarizeFrames([5]).frameCount, 0);
  });

  it('counts several draws in one frame as one picture', () => {
    const frames = [0, 16, 32, 48, 64];
    // Three draws in the frame at 16, none in the frame at 32, one in the frame at 48.
    assert.deepEqual(pictureTimes([17, 20, 30, 50], frames), [16, 48]);
    // A draw exactly at a frame's start belongs to that frame; one before the first frame is not counted.
    assert.deepEqual(pictureTimes([-5, 32, 70], frames), [32, 64]);
    assert.deepEqual(pictureTimes([10], []), []);
  });

  it('counts a captured frame only when the screen changed', () => {
    const frames = [{ time: 30, digest: 'b' }, { time: 0, digest: 'a' }, { time: 10, digest: 'a' }, { time: 40, digest: 'b' }, { time: 50, digest: 'a' }];
    assert.deepEqual(changedFrameTimes(frames), [30, 50]);
    assert.deepEqual(changedFrameTimes([{ time: 5, digest: 'x' }]), []);
  });

  it('reports pictures a second and the longest wait, the ends included', () => {
    // Pictures at 100, 200 and 900 in a window from 0 to 1000: waits of 100, 100, 700 and 100.
    assert.deepEqual(summarizePictures([100, 200, 900, 1500], 0, 1000), { pictures: 3, picturesPerSecond: 3, longestGapMs: 700, p95GapMs: 610 });
    // No picture at all: the whole window is one wait.
    assert.deepEqual(summarizePictures([], 0, 2000), { pictures: 0, picturesPerSecond: 0, longestGapMs: 2000, p95GapMs: 2000 });
  });

  it('counts value changes, not repeats of the same value', () => {
    const changes = [{ time: 0, value: 1 }, { time: 100, value: 1 }, { time: 200, value: 1.1 }, { time: 400, value: 1.2 }, { time: 2500, value: 1.3 }];
    assert.deepEqual(summarizeValueChanges(changes, 0, 2000), { valueChanges: 3, valueChangesPerSecond: 1.5 });
  });

  it('turns a pixel row into the value of the line drawn there', () => {
    const view = { yMin: -6, yMax: 6, height: 596 };
    assert.ok(Math.abs(levelFromPixel(248.33, view) - 1) < 1e-3);
    assert.equal(levelFromPixel(0, view), 6);
    assert.equal(levelFromPixel(null, view), null);
  });

  it('measures how long each value took to appear, and which never did', () => {
    const changes = [{ time: 0, value: 1 }, { time: 100, value: 1.1 }, { time: 200, value: 1.2 }, { time: 300, value: 1.3 }];
    // 1 appears after 40 ms; 1.1 is never drawn; 1.2 appears after 150 ms; 1.3 after 60 ms.
    // The picture of 1.3 at 250 comes before that value was set at 300, so it shows no change at all.
    const pictures = [{ time: 40, value: 1 }, { time: 250, value: 1.3 }, { time: 350, value: 1.2 }, { time: 360, value: 1.3 }, { time: 400, value: 1.3 }];
    assert.deepEqual(probeDelays(changes, pictures, 0.02), {
      probeValues: 4, probeShownShare: 0.75, probeMedianDelayMs: 60, probeP95DelayMs: 141, probeMaxDelayMs: 150,
    });
  });

  it('files a picture under the latest change with its value when a value comes round again', () => {
    // Play wraps: the value 1 is set at 0 and again at 1000. The picture at 1050 shows the second one.
    const changes = [{ time: 0, value: 1 }, { time: 500, value: 2 }, { time: 1000, value: 1 }];
    const pictures = [{ time: 1050, value: 1 }, { time: 600, value: 2 }, { time: 700, value: null }];
    assert.deepEqual(probeDelays(changes, pictures, 0.02), {
      probeValues: 3, probeShownShare: 0.67, probeMedianDelayMs: 75, probeP95DelayMs: 97.5, probeMaxDelayMs: 100,
    });
  });

  it('aggregates repeats by median and range, and keeps failures apart', () => {
    const aggregates = aggregateRuns([
      { case: 'a', picturesPerSecond: 10, status: 'Ready' }, { case: 'a', picturesPerSecond: 14 }, { case: 'a', picturesPerSecond: 11 },
      { case: 'a', error: 'boom' }, { case: 'b', error: 'no slider' },
    ]);
    assert.deepEqual(aggregates[0], { case: 'a', runs: 3, failed: 1, error: 'boom', metrics: { picturesPerSecond: { median: 11, min: 10, max: 14 } } });
    assert.deepEqual(aggregates[1], { case: 'b', runs: 0, failed: 1, error: 'no slider', metrics: {} });
    const table = markdownTable(aggregates, [{ key: 'picturesPerSecond', title: 'Pictures/s' }, { key: 'missing', title: 'Other' }]);
    assert.equal(table.split('\n')[2], '| a | 3 (+1 failed) | 11 (10–14) |  |');
    assert.equal(table.split('\n')[3], '| b | 0 | failed: no slider | |');
  });

  it('measures the waits of a motion from its first move to the picture of its last move', () => {
    // Moves from 100 to 300; pictures at 130, 150, 190, 200 and, at rest, 320 and 900.
    const waits = summarizeMotionWaits([50, 130, 150, 190, 200, 320, 900], 100, 300);
    // The picture at 50 came before the first move; 900 is a refinement at rest.
    assert.deepEqual(waits, { firstResponseMs: 30, longestGapMovingMs: 120 });
    assert.deepEqual(summarizeMotionWaits([130, 150, 190], 100, 300), { firstResponseMs: 30, longestGapMovingMs: 40 });
    assert.deepEqual(summarizeMotionWaits([130], 100, 300), { firstResponseMs: 30, longestGapMovingMs: null });
    assert.deepEqual(summarizeMotionWaits([50], 100, 300), { firstResponseMs: null, longestGapMovingMs: null });
  });
});
