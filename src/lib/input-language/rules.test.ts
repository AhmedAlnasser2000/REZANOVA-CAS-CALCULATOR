// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
import { describe, expect, it } from 'vitest';
import { nodeBinder } from './binder-node';
import { HIDEABLE_RULES, hideableRule, sanitizeHiddenRules } from './rules';

describe('the hideable rules (W0B-1 WIRING1 part 1b)', () => {
  it('are exactly the module\'s warnings and hints, in its order, with its titles', async () => {
    const { rules } = await nodeBinder();
    expect(HIDEABLE_RULES).toEqual(rules.filter(r => r.level === 'warning' || r.level === 'hint'));
    // Every rule has a title in plain words; readings and errors are never hideable.
    expect(rules.every(r => r.title.length > 0 && !/[\\_^{}]/.test(r.title))).toBe(true);
    expect(rules.filter(r => r.level === 'error' || r.level === 'reading').every(r => hideableRule(r.id) === undefined)).toBe(true);
  });

  it('keeps a stored list to hideable ids, each once', () => {
    expect(sanitizeHiddenRules(['unused', 'unreadable', 'unused', 7, 'case-only', 'default-meaning'])).toEqual(['unused', 'case-only']);
  });
});
