// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import assert from 'node:assert/strict';
import { describe, it } from 'node:test';
import {
  GRAPH_BENCH_CASES, GRAPH_BENCH_SLIDER_CASES, GRAPH_BENCH_SLIDER_SCENARIOS, GRAPH_BENCH_STATIC_CASES, GRAPH_BENCH_VIEW_CASES,
  selectGraphBenchCases,
} from './cases.mjs';

describe('graph bench cases', () => {
  it('keeps the gesture suite as the default', () => {
    assert.equal(selectGraphBenchCases(), GRAPH_BENCH_CASES);
    assert.equal(selectGraphBenchCases([], 'sliders'), GRAPH_BENCH_SLIDER_CASES);
    assert.equal(selectGraphBenchCases([], 'static'), GRAPH_BENCH_STATIC_CASES);
    assert.equal(selectGraphBenchCases([], 'view'), GRAPH_BENCH_VIEW_CASES);
    assert.equal(selectGraphBenchCases([], 'all').length,
      GRAPH_BENCH_CASES.length + GRAPH_BENCH_SLIDER_CASES.length + GRAPH_BENCH_STATIC_CASES.length + GRAPH_BENCH_VIEW_CASES.length);
  });

  it('gives every scenario a pan case and a zoom case of the view', () => {
    assert.equal(GRAPH_BENCH_VIEW_CASES.length, 2 * GRAPH_BENCH_SLIDER_SCENARIOS.length);
    for (const scenario of GRAPH_BENCH_SLIDER_SCENARIOS) {
      const cases = GRAPH_BENCH_VIEW_CASES.filter((entry) => entry.scenario === scenario.id);
      assert.deepEqual(cases.map((entry) => entry.gesture), ['view-pan', 'view-zoom'], scenario.id);
      assert.deepEqual(cases.map((entry) => entry.id), [`view-${scenario.id}-pan`, `view-${scenario.id}-zoom`], scenario.id);
    }
  });

  it('gives every slider scenario a drag case and a play case with the slider row first', () => {
    assert.equal(GRAPH_BENCH_SLIDER_CASES.length, 2 * GRAPH_BENCH_SLIDER_SCENARIOS.length);
    for (const scenario of GRAPH_BENCH_SLIDER_SCENARIOS) {
      assert.equal(scenario.calcwizRows[0], 'a=1', scenario.id);
      // Equation.io: a slider with the same range for the drag, its time variable for play, the same rows after.
      assert.equal(scenario.equationIoRows[0], 'a = clamp(1, -3, 3)', scenario.id);
      assert.equal(scenario.equationIoPlay[0], 'a = 3sin(t)', scenario.id);
      assert.deepEqual(scenario.equationIoPlay.slice(1), scenario.equationIoRows.slice(1), scenario.id);
      const gestures = GRAPH_BENCH_SLIDER_CASES.filter((entry) => entry.scenario === scenario.id).map((entry) => entry.gesture);
      assert.deepEqual(gestures, ['slider-drag', 'slider-play'], scenario.id);
    }
    assert.equal(GRAPH_BENCH_SLIDER_SCENARIOS.filter((scenario) => scenario.probe === 'level').length, 1);
    // One still case per scenario; only the complex colouring has no GeoGebra or Graphest form.
    assert.equal(GRAPH_BENCH_STATIC_CASES.length, GRAPH_BENCH_SLIDER_SCENARIOS.length);
    assert.deepEqual(GRAPH_BENCH_SLIDER_SCENARIOS.filter((scenario) => scenario.geogebraRows === null).map((scenario) => scenario.id), ['complex']);
    assert.deepEqual(GRAPH_BENCH_SLIDER_SCENARIOS.filter((scenario) => scenario.graphest === null).map((scenario) => scenario.id), ['complex']);
  });

  it('has unique ids and finds named cases in any suite', () => {
    const ids = selectGraphBenchCases([], 'all').map((entry) => entry.id);
    assert.equal(new Set(ids).size, ids.length);
    assert.deepEqual(selectGraphBenchCases(['slider-sine-play', 'polynomial']).map((entry) => entry.id), ['polynomial', 'slider-sine-play']);
    assert.throws(() => selectGraphBenchCases(['nope']), /Unknown graph bench case/);
    assert.throws(() => selectGraphBenchCases([], 'nope'), /Unknown graph bench suite/);
  });
});
