// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import type { RowInput } from '../../lib/input-language/contract';
import { localBinding } from '../../lib/new-equation/testing/local-binding';
import { blockedNotice, CHOOSE_UNKNOWN } from './useNewEquationRuntime';

const binding = localBinding();

describe('blockedNotice (PAGE-FIX)', () => {
  it('asks for an unknown when the Solve-for list is empty', () => {
    const rows: RowInput[] = [{ keyword: 'param', main: 'k>0' }, { math: 'kx=1' }];
    expect(blockedNotice(binding.read(rows), [], 'real')).toBe(CHOOSE_UNKNOWN);
    expect(blockedNotice(binding.read(rows), ['x'], 'real')).toBeUndefined();
  });

  it('points at the rows, not at a missing unknown, when the binding fails', () => {
    const rows: RowInput[] = [{ keyword: 'let', main: 'u=v+1' }, { keyword: 'let', main: 'v=u-1' }, { math: 'ux=5' }];
    expect(blockedNotice(binding.read(rows), ['x'], 'real')).toBe('Fix the marked rows first.');
  });
});
