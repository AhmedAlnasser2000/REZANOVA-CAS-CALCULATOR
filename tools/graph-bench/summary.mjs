// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// Pure summaries for the Graph benchmark harness: no browser, no clock.
// Times are milliseconds on the page's performance clock.

const round = (value, digits = 1) => (value === null || !Number.isFinite(value) ? null : Number(value.toFixed(digits)));

/** The value at a share of the way through sorted numbers (0.5 is the median). */
export function quantile(values, share) {
  const sorted = values.filter((value) => Number.isFinite(value)).sort((a, b) => a - b);
  if (sorted.length === 0) return null;
  const position = (sorted.length - 1) * share;
  const below = Math.floor(position);
  const above = Math.ceil(position);
  return sorted[below] + (sorted[above] - sorted[below]) * (position - below);
}

/** Animation-frame intervals: how evenly the page was offered frames. */
export function summarizeFrames(frames) {
  const intervals = frames.slice(1).map((value, index) => value - frames[index]).sort((a, b) => a - b);
  if (intervals.length === 0) return { frameCount: 0, avgFrameMs: null, p95FrameMs: null, longFrames: 0 };
  return {
    frameCount: intervals.length,
    avgFrameMs: Number((intervals.reduce((sum, value) => sum + value, 0) / intervals.length).toFixed(2)),
    p95FrameMs: Number(intervals[Math.floor(intervals.length * 0.95)].toFixed(2)),
    longFrames: intervals.filter((value) => value > 34).length,
  };
}

/**
 * The frames in which something was drawn. Several draw calls in one frame are one picture, so each draw time is
 * filed under the last frame that began at or before it; the result is those frames' start times, in order.
 */
export function pictureTimes(drawTimes, frames) {
  if (frames.length === 0) return [];
  const pictures = new Set();
  let index = 0;
  for (const time of [...drawTimes].sort((a, b) => a - b)) {
    if (time < frames[0]) continue;
    while (index + 1 < frames.length && frames[index + 1] <= time) index += 1;
    pictures.add(frames[index]);
  }
  return [...pictures].sort((a, b) => a - b);
}

/** How often new pictures appeared between `start` and `end`, and the longest wait for one. */
export function summarizePictures(times, start, end) {
  const inside = times.filter((time) => time >= start && time <= end).sort((a, b) => a - b);
  const seconds = (end - start) / 1000;
  const gaps = [start, ...inside, end].slice(1).map((time, index, list) => time - (index === 0 ? start : list[index - 1]));
  return {
    pictures: inside.length,
    picturesPerSecond: seconds > 0 ? round(inside.length / seconds) : null,
    longestGapMs: round(Math.max(...gaps)),
    p95GapMs: round(quantile(gaps, 0.95)),
  };
}

/**
 * The times at which the captured screen changed: a frame counts when its content differs from the frame before
 * it. The first frame only sets the starting picture.
 */
export function changedFrameTimes(frames) {
  const ordered = [...frames].sort((a, b) => a.time - b.time);
  return ordered.filter((frame, index) => index > 0 && frame.digest !== ordered[index - 1].digest).map((frame) => frame.time);
}

/**
 * The waits of a motion, apart from its edges: how long the first new picture took after the first move, and
 * the longest time between two pictures until the last move's picture. `summarizePictures` also counts the
 * time before the first move and after the last, which belongs to the driver, not to the tool.
 */
export function summarizeMotionWaits(times, firstMove, lastMove) {
  const sorted = times.filter((time) => time >= firstMove).sort((a, b) => a - b);
  if (sorted.length === 0) return { firstResponseMs: null, longestGapMovingMs: null };
  // The picture of the last move is the first one at or after it; later pictures are refinements at rest.
  const lastIndex = sorted.findIndex((time) => time >= lastMove);
  const moving = lastIndex === -1 ? sorted : sorted.slice(0, lastIndex + 1);
  const gaps = moving.slice(1).map((time, index) => time - moving[index]);
  return { firstResponseMs: round(sorted[0] - firstMove), longestGapMovingMs: gaps.length > 0 ? round(Math.max(...gaps)) : null };
}

/**
 * What the screen did after one input (a typed change, a released slider): how long until it first changed,
 * and how long until it last changed. Both are null when it did not change at all.
 */
export function summarizeAfterInput(times, input) {
  const after = times.filter((time) => time >= input).sort((a, b) => a - b);
  if (after.length === 0) return { firstMs: null, lastMs: null };
  return { firstMs: round(after[0] - input), lastMs: round(after.at(-1) - input) };
}

/** How often the slider's value changed between `start` and `end`. */
export function summarizeValueChanges(changes, start, end) {
  const inside = changes.filter((change) => change.time >= start && change.time <= end);
  const distinct = inside.filter((change, index) => index === 0 || change.value !== inside[index - 1].value);
  const seconds = (end - start) / 1000;
  return { valueChanges: distinct.length, valueChangesPerSecond: seconds > 0 ? round(distinct.length / seconds) : null };
}

/**
 * For a picture that shows the slider's value (the line y = a): how long each value took to appear.
 * Each picture belongs to the latest change, at or before it, whose value it draws within `tolerance` (a value
 * can come round again, as when play wraps). A change's delay runs to the first picture that belongs to it; a
 * change with no picture was never shown.
 */
export function probeDelays(changes, pictures, tolerance) {
  const distinct = changes.filter((change, index) => index === 0 || change.value !== changes[index - 1].value);
  const firstShown = new Array(distinct.length).fill(null);
  for (const picture of [...pictures].sort((a, b) => a.time - b.time)) {
    if (picture.value === null || picture.value === undefined) continue;
    for (let index = distinct.length - 1; index >= 0; index -= 1) {
      if (distinct[index].time > picture.time || Math.abs(distinct[index].value - picture.value) > tolerance) continue;
      firstShown[index] ??= picture.time;
      break;
    }
  }
  const delays = firstShown.flatMap((time, index) => (time === null ? [] : [time - distinct[index].time]));
  return {
    probeValues: distinct.length,
    probeShownShare: distinct.length > 0 ? round(delays.length / distinct.length, 2) : null,
    probeMedianDelayMs: round(quantile(delays, 0.5)),
    probeP95DelayMs: round(quantile(delays, 0.95)),
    probeMaxDelayMs: round(delays.length > 0 ? Math.max(...delays) : null),
  };
}

/** The value a horizontal line drawn at pixel row `y` stands for, in a view from yMin to yMax that is `height` pixels tall. */
export function levelFromPixel(y, view) {
  return y === null || y === undefined ? null : view.yMax - (y / view.height) * (view.yMax - view.yMin);
}

/** Median, least and greatest of every numeric measurement over the repeats of each case. */
export function aggregateRuns(results) {
  const byCase = new Map();
  for (const result of results) {
    if (!byCase.has(result.case)) byCase.set(result.case, []);
    byCase.get(result.case).push(result);
  }
  return [...byCase.entries()].map(([id, runs]) => {
    const failed = runs.filter((run) => run.error);
    const good = runs.filter((run) => !run.error);
    const metrics = {};
    for (const key of new Set(good.flatMap((run) => Object.keys(run)))) {
      const values = good.map((run) => run[key]).filter((value) => typeof value === 'number' && Number.isFinite(value));
      if (values.length === 0) continue;
      metrics[key] = { median: round(quantile(values, 0.5), 2), min: round(Math.min(...values), 2), max: round(Math.max(...values), 2) };
    }
    return { case: id, runs: good.length, failed: failed.length, error: failed[0]?.error ?? null, metrics };
  });
}

/** A markdown table of chosen measurements: the median, with the range in brackets when the repeats differ. */
export function markdownTable(aggregates, columns) {
  const cell = (metric) => {
    if (!metric) return '';
    return metric.min === metric.max ? String(metric.median) : `${metric.median} (${metric.min}–${metric.max})`;
  };
  const header = `| Case | Runs | ${columns.map((column) => column.title).join(' | ')} |`;
  const rule = `| --- | --- | ${columns.map(() => '---').join(' | ')} |`;
  const rows = aggregates.map((entry) => (entry.runs === 0
    ? `| ${entry.case} | 0 | failed: ${entry.error ?? 'unknown'} |${' |'.repeat(Math.max(0, columns.length - 1))}`
    : `| ${entry.case} | ${entry.runs}${entry.failed ? ` (+${entry.failed} failed)` : ''} | ${columns.map((column) => cell(entry.metrics[column.key])).join(' | ')} |`));
  return [header, rule, ...rows].join('\n');
}
