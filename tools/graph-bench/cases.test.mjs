import assert from 'node:assert/strict';
import { describe, it } from 'node:test';
import { GRAPH_BENCH_CASES, GRAPH_BENCH_SLIDER_CASES, GRAPH_BENCH_SLIDER_SCENARIOS, selectGraphBenchCases } from './cases.mjs';

describe('graph bench cases', () => {
  it('keeps the gesture suite as the default', () => {
    assert.equal(selectGraphBenchCases(), GRAPH_BENCH_CASES);
    assert.equal(selectGraphBenchCases([], 'sliders'), GRAPH_BENCH_SLIDER_CASES);
    assert.equal(selectGraphBenchCases([], 'all').length, GRAPH_BENCH_CASES.length + GRAPH_BENCH_SLIDER_CASES.length);
  });

  it('gives every slider scenario a drag case and a play case with the slider row first', () => {
    assert.equal(GRAPH_BENCH_SLIDER_CASES.length, 2 * GRAPH_BENCH_SLIDER_SCENARIOS.length);
    for (const scenario of GRAPH_BENCH_SLIDER_SCENARIOS) {
      assert.equal(scenario.calcwizRows[0], 'a=1', scenario.id);
      const gestures = GRAPH_BENCH_SLIDER_CASES.filter((entry) => entry.scenario === scenario.id).map((entry) => entry.gesture);
      assert.deepEqual(gestures, ['slider-drag', 'slider-play'], scenario.id);
    }
    assert.equal(GRAPH_BENCH_SLIDER_SCENARIOS.filter((scenario) => scenario.probe === 'level').length, 1);
  });

  it('has unique ids and finds named cases in any suite', () => {
    const ids = selectGraphBenchCases([], 'all').map((entry) => entry.id);
    assert.equal(new Set(ids).size, ids.length);
    assert.deepEqual(selectGraphBenchCases(['slider-sine-play', 'polynomial']).map((entry) => entry.id), ['polynomial', 'slider-sine-play']);
    assert.throws(() => selectGraphBenchCases(['nope']), /Unknown graph bench case/);
    assert.throws(() => selectGraphBenchCases([], 'nope'), /Unknown graph bench suite/);
  });
});
