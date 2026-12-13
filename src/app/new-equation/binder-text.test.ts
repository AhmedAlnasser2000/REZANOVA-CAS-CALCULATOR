// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
import { describe, expect, it } from 'vitest';
import { plainBinderText } from './binder-text';

describe('binder texts as plain words (W0B-1 WIRING1 part 1b)', () => {
  it('reads the maths out and keeps the prose', () => {
    const plain = plainBinderText('\\(x_n\\) could be a label or a product of declared names.');
    expect(plain).toMatch(/could be a label or a product of declared names\.$/);
    expect(plain).not.toMatch(/\\\(|\\\)|_\{|\\[a-z]/);
    expect(plainBinderText('plain words.')).toBe('plain words.');
  });
});
