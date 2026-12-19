// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import { createGraphSampleResults } from './graph-sample-results';

type Result = { name: string };

function keeper() {
  const released: string[] = [];
  const results = createGraphSampleResults<Result>((result) => { released.push(result.name); });
  return { released, results };
}

const A = { name: 'A' };
const B = { name: 'B' };
const C = { name: 'C' };

describe('the Graph controller’s sample results', () => {
  it('releases each replaced result once, after it is no longer drawn, and never the newest', () => {
    const { released, results } = keeper();
    results.replace(A);
    results.settle(A);
    expect(released).toEqual([]);
    results.replace(B);
    results.settle(B);
    expect(released).toEqual(['A']);
    results.replace(null);
    results.settle(null);
    expect(released).toEqual(['A', 'B']);
    expect(results.newest()).toBeNull();
  });

  it('keeps a result that an earlier render still draws until a later render', () => {
    const { released, results } = keeper();
    results.replace(A);
    results.settle(A);
    results.replace(B);
    results.settle(A);
    expect(released).toEqual([]);
    expect(results.newest()).toBe(B);
    results.settle(B);
    expect(released).toEqual(['A']);
  });

  // GUIDE8 found this: results arriving close together, with an earlier render's effect still to run.
  it('releases each result once when results arrive while an earlier render’s effect is still to run', () => {
    const { released, results } = keeper();
    results.replace(A);
    results.replace(B);
    results.settle(A);
    expect(results.newest()).toBe(B);
    results.replace(C);
    results.settle(C);
    expect(released.sort()).toEqual(['A', 'B']);
    expect(results.newest()).toBe(C);
  });

  it('releases everything once when the graph closes, and nothing after', () => {
    const { released, results } = keeper();
    results.replace(A);
    results.replace(B);
    results.settle(B);
    results.replace(C);
    results.dispose();
    expect(released.sort()).toEqual(['A', 'B', 'C']);
    results.dispose();
    results.settle(null);
    expect(released).toHaveLength(3);
    expect(results.newest()).toBeNull();
  });
});
