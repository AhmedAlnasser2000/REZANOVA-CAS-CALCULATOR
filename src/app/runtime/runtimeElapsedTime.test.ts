// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import {
  formatRuntimeElapsedFinal,
  formatRuntimeElapsedRunning,
  runtimeElapsedMs,
} from './runtimeElapsedTime';

describe('runtime elapsed time formatting', () => {
  it('formats running durations as whole seconds', () => {
    expect(formatRuntimeElapsedRunning(0)).toBe('0s');
    expect(formatRuntimeElapsedRunning(999)).toBe('0s');
    expect(formatRuntimeElapsedRunning(1000)).toBe('1s');
    expect(formatRuntimeElapsedRunning(2400)).toBe('2s');
  });

  it('formats final durations with two decimals and a visible minimum', () => {
    expect(formatRuntimeElapsedFinal(0)).toBe('0.01s');
    expect(formatRuntimeElapsedFinal(4)).toBe('0.01s');
    expect(formatRuntimeElapsedFinal(40)).toBe('0.04s');
    expect(formatRuntimeElapsedFinal(1234)).toBe('1.23s');
  });

  it('computes non-negative elapsed milliseconds', () => {
    expect(runtimeElapsedMs(1000, 2300)).toBe(1300);
    expect(runtimeElapsedMs(2300, 1000)).toBe(0);
  });
});
